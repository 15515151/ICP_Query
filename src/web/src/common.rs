use gloo_net::http::Request;
use serde_json::Value;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlDialogElement, HtmlInputElement};
use yew::prelude::*;

pub const KINDS: [(&str, &str, &str); 4] = [
    ("web", "网站", "globe2"),
    ("app", "App", "phone"),
    ("mapp", "小程序", "grid"),
    ("kapp", "快应用", "lightning-charge"),
];

pub fn kind_label(kind: &str) -> String {
    let name = KINDS
        .iter()
        .find(|item| item.0 == kind.trim_start_matches('b'))
        .map_or(kind, |item| item.1);
    if kind.starts_with('b') {
        format!("违规{name}")
    } else {
        name.into()
    }
}

pub fn icon(name: &str) -> Html {
    html! { <i class={format!("bi bi-{name}")} aria-hidden="true"></i> }
}

pub fn text(value: &Value, field: &str) -> String {
    match &value[field] {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        _ => String::new(),
    }
}

pub fn integer(value: &Value, field: &str, fallback: u32) -> u32 {
    text(value, field).parse().unwrap_or(fallback)
}

pub fn field(node: &NodeRef) -> String {
    node.cast::<HtmlInputElement>()
        .map(|field| field.value())
        .unwrap_or_default()
}

pub async fn api(method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let request = match method {
        "POST" => Request::post(path),
        "PUT" => Request::put(path),
        "DELETE" => Request::delete(path),
        _ => Request::get(path),
    }
    .header("Accept", "application/json");
    let response = match body {
        Some(data) => {
            request
                .json(&data)
                .map_err(|_| "请求数据格式错误")?
                .send()
                .await
        }
        None => request.send().await,
    }
    .map_err(|_| "无法连接服务，请检查网络并重试。")?;
    if response.status() == 401 && path != "/api/auth/login" {
        if let Some(window) = web_sys::window() {
            let _ = window.dispatch_event(&web_sys::Event::new("icp-session-expired").unwrap());
        }
    }
    let data: Value = response
        .json()
        .await
        .map_err(|_| format!("服务返回了无法解析的响应（HTTP {}）", response.status()))?;
    if !response.ok() || !(200..300).contains(&integer(&data, "code", 500)) {
        let message = data["message"]
            .as_str()
            .or(data["msg"].as_str())
            .unwrap_or("请求失败");
        return Err(match response.headers().get("Retry-After") {
            Some(wait) => format!("{message}，请在 {wait} 秒后再试。"),
            None => message.into(),
        });
    }
    Ok(data)
}

#[derive(Clone, PartialEq)]
pub enum Load {
    Pending,
    Done(Value),
    Failed(String),
}

#[hook]
pub fn use_load(path: String, revision: u32) -> Load {
    let result = use_state(|| None::<(String, u32, Load)>);
    {
        let result = result.clone();
        use_effect_with((path.clone(), revision), move |(path, rev)| {
            let active = Rc::new(Cell::new(true));
            let alive = active.clone();
            let path = path.clone();
            let rev = *rev;
            spawn_local(async move {
                let response = api("GET", &path, None).await;
                if alive.get() {
                    let load = match response {
                        Ok(data) => Load::Done(data),
                        Err(err) => Load::Failed(err),
                    };
                    result.set(Some((path, rev, load)));
                }
            });
            move || active.set(false)
        });
    }
    result
        .as_ref()
        .filter(|(url, rev, _)| *url == path && *rev == revision)
        .map_or(Load::Pending, |item| item.2.clone())
}

pub fn error_line(message: &str) -> Html {
    html! { <p class="error-line" role="alert">{icon("exclamation-circle")}{message}</p> }
}

pub fn empty(symbol: &str, title: &str, hint: &str) -> Html {
    html! { <div class="empty"><span class="empty-symbol">{icon(symbol)}</span><strong>{title}</strong><p>{hint}</p></div> }
}

pub fn change(revision: &UseStateHandle<u32>) -> Callback<MouseEvent> {
    let revision = revision.clone();
    Callback::from(move |_| revision.set(*revision + 1))
}

#[derive(Properties, PartialEq)]
pub struct PagerProps {
    pub page: u32,
    pub pages: u32,
    pub onpage: Callback<u32>,
}

#[function_component(Pager)]
pub fn pager(props: &PagerProps) -> Html {
    let page = props.page;
    let prev = props.onpage.reform(move |_| page.saturating_sub(1).max(1));
    let next = props.onpage.reform(move |_| page + 1);
    html! { <nav class="pager" aria-label="分页"><button class="icon-btn" aria-label="上一页" title="上一页" disabled={page <= 1} onclick={prev}>{icon("chevron-left")}</button>
    <span>{format!("{page} / {}", props.pages.max(1))}</span><button class="icon-btn" aria-label="下一页" title="下一页" disabled={page >= props.pages} onclick={next}>{icon("chevron-right")}</button></nav> }
}

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub title: AttrValue,
    pub onclose: Callback<()>,
    pub children: Children,
}

#[function_component(Modal)]
pub fn modal(props: &ModalProps) -> Html {
    let node = use_node_ref();
    {
        let node = node.clone();
        use_effect_with((), move |_| {
            let dialog = node.cast::<HtmlDialogElement>().unwrap();
            let _ = dialog.show_modal();
            move || dialog.close()
        });
    }
    html! { <dialog ref={node} aria-labelledby="dialog-title" onclose={props.onclose.reform(|_| ())}>
        <div class="dialog-head"><h1 id="dialog-title">{&props.title}</h1><form method="dialog"><button class="icon-btn" aria-label="关闭" title="关闭">{icon("x-lg")}</button></form></div>
        {for props.children.iter()}
    </dialog> }
}

#[derive(Properties, PartialEq)]
pub struct CopyProps {
    pub value: AttrValue,
}

#[function_component(CopyButton)]
pub fn copy_button(props: &CopyProps) -> Html {
    let notice = use_state(String::new);
    let onclick = {
        let value = props.value.clone();
        let notice = notice.clone();
        Callback::from(move |_| {
            let value = value.clone();
            let notice = notice.clone();
            spawn_local(async move {
                let Some(window) = web_sys::window() else {
                    return;
                };
                let clipboard = window.navigator().clipboard();
                let copied = !clipboard.is_undefined()
                    && JsFuture::from(clipboard.write_text(&value)).await.is_ok();
                notice.set(
                    if copied {
                        "已复制"
                    } else {
                        "请选中文本复制"
                    }
                    .into(),
                );
            });
        })
    };
    html! { <span class="copy-action"><small role="status">{&*notice}</small><button type="button" class="icon-btn" title="复制" aria-label="复制" {onclick}>{icon("copy")}</button></span> }
}

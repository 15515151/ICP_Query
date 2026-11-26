mod common;
mod history;
mod keys;
mod query;
mod reference;

use common::{api, error_line, field, icon, use_load, Load};
use gloo_events::EventListener;
use serde_json::json;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

const NAV: [(&str, &str, &str); 4] = [
    ("query", "备案查询", "search"),
    ("history", "查询历史", "clock-history"),
    ("keys", "API 密钥", "key"),
    ("api", "接口文档", "braces"),
];

fn route() -> String {
    let hash = web_sys::window()
        .unwrap()
        .location()
        .hash()
        .unwrap_or_default();
    NAV.iter()
        .find(|item| item.0 == hash.trim_start_matches('#'))
        .map_or("query", |item| item.0)
        .into()
}

#[derive(Properties, PartialEq)]
struct LoginProps {
    onlogin: Callback<()>,
}

#[function_component(Login)]
fn login(props: &LoginProps) -> Html {
    let user = use_node_ref();
    let password = use_node_ref();
    let busy = use_state(|| false);
    let error = use_state(String::new);
    let onsubmit = {
        let user = user.clone();
        let password = password.clone();
        let error = error.clone();
        let busy = busy.clone();
        let done = props.onlogin.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if *busy {
                return;
            }
            let payload = json!({"username":field(&user).trim(),"password":field(&password)});
            let (busy, error, done) = (busy.clone(), error.clone(), done.clone());
            busy.set(true);
            error.set(String::new());
            spawn_local(async move {
                match api("POST", "/api/auth/login", Some(payload)).await {
                    Ok(_) => done.emit(()),
                    Err(msg) => error.set(msg),
                }
                busy.set(false);
            });
        })
    };
    html! { <section class="login"><h1>{"登录工作台"}</h1><form {onsubmit} class="stack">
    <label>{"账号"}<input ref={user} name="username" autocomplete="username" required=true autofocus=true /></label>
    <label>{"密码"}<input ref={password} type="password" name="password" autocomplete="current-password" required=true /></label>
    if !error.is_empty() { {error_line(&error)} }<button class="primary" disabled={*busy}>{if *busy {"正在登录…"} else {"登录"}}</button></form></section> }
}

#[function_component(Console)]
fn console() -> Html {
    let page = use_state(route);
    let revision = use_state(|| 0);
    let status = use_load("/api/auth/status".into(), *revision);
    let account = match &status {
        Load::Done(data) => data["data"]["username"].as_str(),
        _ => None,
    };
    let refresh = {
        let revision = revision.clone();
        Callback::from(move |()| revision.set(*revision + 1))
    };
    {
        let page = page.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().unwrap();
            let listener = EventListener::new(&window, "hashchange", move |_| page.set(route()));
            move || drop(listener)
        });
    }
    {
        let refresh = refresh.clone();
        use_effect_with(*revision, move |_| {
            let window = web_sys::window().unwrap();
            let listener =
                EventListener::new(&window, "icp-session-expired", move |_| refresh.emit(()));
            move || drop(listener)
        });
    }
    let label = NAV.iter().find(|item| item.0 == *page).unwrap().1;
    use_effect_with(label, move |title| {
        web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .set_title(&format!("{title} · ICP 备案索引"));
    });
    let nav = |entry: &(&str, &str, &str)| {
        let (slug, name, symbol) = *entry;
        let active = slug == *page;
        html! { <a href={format!("#{slug}")} class={classes!("nav-link",active.then_some("current"))} aria-current={active.then_some("page")}>{icon(symbol)}<span>{name}</span></a> }
    };
    let logout_error = use_state(String::new);
    let logout = {
        let refresh = refresh.clone();
        let logout_error = logout_error.clone();
        Callback::from(move |_| {
            let refresh = refresh.clone();
            let logout_error = logout_error.clone();
            spawn_local(async move {
                match api("POST", "/api/auth/logout", None).await {
                    Ok(_) => {
                        logout_error.set(String::new());
                        refresh.emit(());
                    }
                    Err(err) => logout_error.set(err),
                }
            });
        })
    };
    html! { <div class="shell"><a href="#workspace" class="skip" onclick={Callback::from(|event: MouseEvent| {event.prevent_default(); if let Some(node) = web_sys::window().unwrap().document().unwrap().get_element_by_id("workspace").and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()){ let _ = node.focus(); }})}>{"跳到工作区"}</a>
    <aside class="rail"><a class="brand" href="#query"><img src="/static/console-mark.svg" alt="" width="40" height="40"/><span><strong>{"备案索引"}</strong><small>{"ICP Index"}</small></span></a>
        <nav class="rail-nav" aria-label="主导航"><div class="nav-group"><span class="rail-label">{"工作区"}</span>{for NAV[..2].iter().map(nav)}</div>
            <div class="nav-group"><span class="rail-label">{"开发者"}</span>{for NAV[2..].iter().map(nav)}</div>
            <a class="nav-link tools" href="/tools#batch" title="批量任务、日志与配置">{icon("sliders")}<span>{"兼容工具"}</span>{icon("box-arrow-up-right")}</a>
        </nav><div class="rail-foot"><span class="runtime-dot"></span>{"WebAssembly"}</div>
    </aside><div class="desk"><header class="topbar"><div class="crumb">{icon("layout-sidebar")}<span>{"工作台"}</span><span>{"/"}</span><b>{label}</b></div>
        <div class="account">{icon("person-circle")}<span>{match &status { Load::Done(data) if data["data"]["enable"] == false => "开放模式", Load::Pending => "连接中", _ => account.unwrap_or("未登录") }}</span>
        if account.is_some() { <button class="icon-btn" aria-label="退出登录" title="退出登录" onclick={logout}>{icon("box-arrow-right")}</button> }</div></header>
        <main id="workspace" tabindex="-1">if !logout_error.is_empty() { {error_line(&logout_error)} }
        {match status {
            Load::Pending => html!{ <p role="status">{"正在连接工作台…"}</p> },
            Load::Failed(msg) => html!{ <>{error_line(&msg)}<button class="secondary" onclick={refresh.reform(|_| ())}>{"重新连接"}</button></> },
            Load::Done(ref data) if data["data"]["authenticated"] != true => html!{ <Login onlogin={refresh}/> },
            Load::Done(ref data) => match page.as_str() {
                    "keys" => html!{ <keys::Keys enabled={data["data"]["keys_ready"] == true}/> }, "history" => html!{ <history::History/> },
                "api" => html!{ <reference::Reference/> }, _ => html!{ <query::Query/> },
            },
        }}</main></div></div> }
}

#[wasm_bindgen(start)]
pub fn start() {
    let root = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("console")
        .unwrap();
    yew::Renderer::<Console>::with_root(root).render();
}

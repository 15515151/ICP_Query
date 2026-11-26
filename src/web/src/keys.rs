use crate::common::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct KeysProps {
    pub enabled: bool,
}

#[function_component(Keys)]
pub fn keys(props: &KeysProps) -> Html {
    if props.enabled {
        return html! { <KeyList/> };
    }
    html! { <><header class="page-head"><h1>{"API 密钥"}</h1></header><section class="locked"><span class="empty-symbol">{icon("lock")}</span><h2>{"密钥管理未开放"}</h2>
    <p>{"在 config.yml 中设置 auth.enable: true，更换默认账号密码与签名密钥，重启并登录后即可管理密钥。"}</p><a class="secondary" href="#api">{icon("braces")}{"查看接口文档"}</a></section></> }
}

#[derive(Clone, PartialEq)]
enum KeyDialog {
    Edit(Option<Value>),
    Revoke(Value),
    Secret(String),
}

fn short_time(value: &Value) -> String {
    let Some(seconds) = value.as_f64() else {
        return "尚未使用".into();
    };
    let date = js_sys::Date::new(&(seconds * 1000.0).into());
    format!(
        "{}-{:02}-{:02} {:02}:{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date(),
        date.get_hours(),
        date.get_minutes()
    )
}

#[function_component(KeyList)]
fn key_list() -> Html {
    let revision = use_state(|| 0_u32);
    let loaded = use_load("/api/keys".into(), *revision);
    let dialog = use_state(|| None::<KeyDialog>);
    let create = {
        let dialog = dialog.clone();
        Callback::from(move |_| dialog.set(Some(KeyDialog::Edit(None))))
    };
    let close = {
        let dialog = dialog.clone();
        Callback::from(move |_| dialog.set(None))
    };
    let saved = {
        let dialog = dialog.clone();
        let revision = revision.clone();
        Callback::from(move |key: Option<String>| {
            dialog.set(key.map(KeyDialog::Secret));
            revision.set(*revision + 1);
        })
    };
    html! { <><header class="page-head"><div><h1>{"API 密钥"}</h1><p>{"当前账号的查询凭据与调用额度。"}</p></div><button class="primary" onclick={create}>{icon("plus-lg")}{"创建密钥"}</button></header>
    <div class="section-head ruled"><h2>{"我的密钥"}</h2><button class="icon-btn" title="刷新用量" aria-label="刷新用量" onclick={change(&revision)}>{icon("arrow-clockwise")}</button></div>
    {match loaded { Load::Pending => html!{<p role="status">{"正在读取密钥…"}</p>}, Load::Failed(msg) => error_line(&msg), Load::Done(data) => {
        if let Some(rows) = data["data"].as_array().filter(|rows| !rows.is_empty()) { html!{<div class="table-scroll" tabindex="0" aria-label="密钥列表"><table><thead><tr>{for ["密钥名称","状态","每分钟限额","今日用量 / 日限额","累计调用","最后使用","操作"].map(|title| html!{<th scope="col">{title}</th>})}</tr></thead><tbody>
        {for rows.iter().map(|row| { let edit = {let dialog = dialog.clone();let row=row.clone();Callback::from(move |_|dialog.set(Some(KeyDialog::Edit(Some(row.clone())))))};
            let revoke = {let dialog = dialog.clone();let row=row.clone();Callback::from(move |_|dialog.set(Some(KeyDialog::Revoke(row.clone()))))};
            let enabled = row["enabled"] == true;
            html!{<tr><td><strong>{text(row,"name")}</strong><small class="table-sub"><code>{text(row,"prefix")}{"…"}</code></small></td>
                <td><span class={classes!("badge",enabled.then_some("enabled"))}>{if enabled {"启用"} else {"停用"}}</span></td><td>{text(row,"rpm")}</td>
                <td class="quota-cell"><span>{format!("{} / {}",text(row,"daily_used"),text(row,"daily_limit"))}</span><small class={classes!("table-sub",(row["daily_remaining"] == 0).then_some("danger-text"))}>{format!("剩余 {} 次",text(row,"daily_remaining"))}</small></td>
                <td>{text(row,"requests")}</td><td>{short_time(&row["last_used_at"])}</td>
                <td><div class="row-actions"><button class="icon-btn" title="编辑密钥" aria-label={format!("编辑 {}",text(row,"name"))} onclick={edit}>{icon("pencil")}</button>
                <button class="icon-btn danger-text" title="撤销密钥" aria-label={format!("撤销 {}",text(row,"name"))} onclick={revoke}>{icon("trash3")}</button></div></td></tr>}
        })}</tbody></table></div>} } else {empty("key", "尚无 API 密钥", "为第一个调用方创建独立密钥。")}
    }}}
    <div class="note">{icon("clock-history")}<span>{"日额度在北京时间 00:00 重置。修改限额不会清空已用次数。"}</span><a href="#api">{"接口文档"}</a></div>
    {match &*dialog {
        Some(KeyDialog::Edit(row)) => html!{ <Editor row={row.clone()} onclose={close.clone()} onsaved={saved.clone()}/> },
        Some(KeyDialog::Revoke(row)) => html!{ <Revoke row={row.clone()} onclose={close.clone()} ondone={saved.reform(|_| None)}/> },
        Some(KeyDialog::Secret(key)) => html!{ <Modal title="密钥已创建" onclose={close.clone()}><div class="stack"><p>{"完整密钥只显示这一次。关闭前请将它保存到调用方的密钥存储中。"}</p>
            <div class="secret"><code>{key}</code><CopyButton value={key.clone()}/></div><form method="dialog" class="actions"><button class="primary" autofocus=true>{"已保存，关闭"}</button></form></div></Modal> }, None => Html::default(),
    }}</> }
}

#[derive(Properties, PartialEq)]
struct EditorProps {
    row: Option<Value>,
    onclose: Callback<()>,
    onsaved: Callback<Option<String>>,
}

#[function_component(Editor)]
fn editor(props: &EditorProps) -> Html {
    let record = props.row.as_ref();
    let name = use_node_ref();
    let rpm = use_node_ref();
    let daily_limit = use_node_ref();
    let enabled = use_node_ref();
    let busy = use_state(|| false);
    let error = use_state(String::new);
    let onsubmit = {
        let (name, rpm, daily_limit, enabled, busy, error, done) = (
            name.clone(),
            rpm.clone(),
            daily_limit.clone(),
            enabled.clone(),
            busy.clone(),
            error.clone(),
            props.onsaved.clone(),
        );
        let id = record.map(|row| text(row, "id"));
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if *busy {
                return;
            }
            let name = field(&name).trim().to_string();
            let rpm = field(&rpm).parse::<u32>().unwrap_or(0);
            let daily_limit = field(&daily_limit).parse::<u32>().unwrap_or(0);
            if name.is_empty() || !(1..=600).contains(&rpm) || !(1..=864000).contains(&daily_limit)
            {
                error.set("请输入名称、1 至 600 的分钟限额和 1 至 864000 的日限额。".into());
                return;
            }
            let body = json!({"name":name,"rpm":rpm,"daily_limit":daily_limit,"enabled":enabled.cast::<HtmlInputElement>().is_none_or(|node|node.checked())});
            let (path, method) = match &id {
                Some(id) => (format!("/api/keys/{id}"), "PUT"),
                None => ("/api/keys".into(), "POST"),
            };
            busy.set(true);
            error.set(String::new());
            let (busy, error, done) = (busy.clone(), error.clone(), done.clone());
            spawn_local(async move {
                match api(method, &path, Some(body)).await {
                    Ok(data) => done.emit(data["data"]["key"].as_str().map(String::from)),
                    Err(msg) => error.set(msg),
                }
                busy.set(false);
            });
        })
    };
    html! {<Modal title={if record.is_some(){"编辑密钥"}else{"创建密钥"}} onclose={props.onclose.clone()}><form class="stack" {onsubmit}>
    <label>{"密钥名称"}<input ref={name} value={record.map(|row|text(row,"name")).unwrap_or_default()} placeholder="如：内部报表" maxlength="64" required=true autofocus=true/></label>
    <div class="quota-fields"><label>{"每分钟限额"}<input ref={rpm} type="number" min="1" max="600" step="1" required=true value={record.map(|row|text(row,"rpm")).unwrap_or_else(||"30".into())}/><small>{"1 至 600 次"}</small></label>
    <label>{"每日限额"}<input ref={daily_limit} type="number" min="1" max="864000" step="1" required=true value={record.map(|row|text(row,"daily_limit")).unwrap_or_else(||"1000".into())}/><small>{"北京时间 00:00 重置"}</small></label></div>
    if let Some(row) = record { <label class="check"><input ref={enabled} type="checkbox" checked={row["enabled"] == true}/>{"启用这把密钥"}</label> }
    if !error.is_empty() { {error_line(&error)} }<div class="actions"><button class="secondary" type="button" disabled={*busy} onclick={props.onclose.reform(|_|())}>{"取消"}</button>
    <button class="primary" disabled={*busy}>{if *busy {"保存中…"} else if record.is_some(){"保存修改"}else{"创建密钥"}}</button></div></form></Modal>}
}

#[derive(Properties, PartialEq)]
struct RevokeProps {
    row: Value,
    onclose: Callback<()>,
    ondone: Callback<()>,
}

#[function_component(Revoke)]
fn revoke(props: &RevokeProps) -> Html {
    let busy = use_state(|| false);
    let error = use_state(String::new);
    let onclick = {
        let done = props.ondone.clone();
        let busy = busy.clone();
        let error = error.clone();
        let path = format!("/api/keys/{}", text(&props.row, "id"));
        Callback::from(move |_| {
            if *busy {
                return;
            }
            busy.set(true);
            let (done, busy, error, path) =
                (done.clone(), busy.clone(), error.clone(), path.clone());
            spawn_local(async move {
                match api("DELETE", &path, None).await {
                    Ok(_) => done.emit(()),
                    Err(msg) => error.set(msg),
                }
                busy.set(false);
            });
        })
    };
    html! {<Modal title="撤销密钥？" onclose={props.onclose.clone()}><p>{format!("撤销「{}」后，使用它的调用方将立即失去访问权限。此操作无法撤销。",text(&props.row,"name"))}</p>
    if !error.is_empty() { {error_line(&error)} }<div class="actions"><button class="secondary" autofocus=true disabled={*busy} onclick={props.onclose.reform(|_|())}>{"保留密钥"}</button><button class="danger" disabled={*busy} {onclick}>{"确认撤销"}</button></div></Modal>}
}

use crate::common::*;
use serde_json::Value;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct Search {
    kind: String,
    term: String,
    page: u32,
    size: u32,
}

#[derive(Properties, PartialEq)]
pub struct RecordsProps {
    pub data: Value,
    pub kind: String,
}

#[function_component(Records)]
pub fn records(props: &RecordsProps) -> Html {
    let data = &props.data;
    let rows: Vec<&Value> = if let Some(list) = data["list"].as_array().or(data.as_array()) {
        list.iter().collect()
    } else if data
        .as_object()
        .is_some_and(|obj| !obj.is_empty() && !obj.contains_key("list"))
    {
        vec![data]
    } else {
        vec![]
    };
    if rows.is_empty() {
        return empty("inbox", "没有匹配记录", "可更换关键词或服务类别后重试。");
    }
    let black = props.kind.starts_with('b');
    let columns: Vec<(&str, &[&str])> = if black {
        vec![
            (
                "名称或域名",
                &["domain", "domainName", "serviceName", "name"],
            ),
            ("违规级别", &["blackListLevel", "blacklistLevel"]),
        ]
    } else {
        vec![
            ("服务名称 / 域名", &["domain", "serviceName"]),
            ("主办单位", &["unitName"]),
            ("备案号", &["serviceLicence", "mainLicence"]),
            ("审核日期", &["updateRecordTime"]),
        ]
    };
    let detail = record_rows(rows, &columns);
    html! { <div class="table-scroll" tabindex="0" aria-label="查询结果表格"><table><thead><tr>{for columns.iter().map(|(name, _)| html!{<th scope="col">{*name}</th>})}<th scope="col">{"详情"}</th></tr></thead><tbody>{detail}</tbody></table></div> }
}

fn record_rows(rows: Vec<&Value>, columns: &[(&str, &[&str])]) -> Html {
    rows.into_iter().map(|row| html!{ <tr>{for columns.iter().map(|(_, fields)| {
        let value = fields.iter().map(|field| text(row, field)).find(|v| !v.is_empty()).unwrap_or_else(|| "—".into());
        html!{ <td>{value}</td> }
    })}<td><details><summary>{"字段"}</summary><pre class="record-json">{serde_json::to_string_pretty(row).unwrap_or_default()}</pre></details></td></tr> }).collect()
}

#[derive(Properties, PartialEq)]
struct ResultsProps {
    search: Search,
    revision: u32,
    onpage: Callback<u32>,
    ondone: Callback<()>,
}

#[function_component(Results)]
fn results(props: &ResultsProps) -> Html {
    let search = &props.search;
    let mut path = format!(
        "/query/{}?search={}",
        search.kind,
        js_sys::encode_uri_component(&search.term)
    );
    if !search.kind.starts_with('b') {
        path.push_str(&format!(
            "&pageNum={}&pageSize={}",
            search.page, search.size
        ));
    }
    let output = use_load(path.clone(), props.revision);
    let done = matches!(&output, Load::Done(_));
    {
        let ondone = props.ondone.clone();
        use_effect_with((path, props.revision, done), move |(_, _, ready)| {
            if *ready {
                ondone.emit(());
            }
        });
    }
    match output {
        Load::Pending => {
            html! { <p class="waiting" role="status">{icon("hourglass-split")}{"正在查询…"}</p> }
        }
        Load::Failed(msg) => error_line(&msg),
        Load::Done(data) => {
            let params = &data["params"];
            let pages = integer(params, "pages", 1).max(1);
            html! { <><div class="results-meta"><span>{kind_label(&search.kind)}{" · "}<strong>{&search.term}</strong></span>
            if !params["total"].is_null() { <span>{format!("共 {} 条", text(params,"total"))}</span> }</div>
            <Records data={params.clone()} kind={search.kind.clone()}/>
            if pages > 1 { <Pager page={search.page} {pages} onpage={props.onpage.clone()}/> }</> }
        }
    }
}

#[derive(Properties, PartialEq)]
struct RecentProps {
    revision: u32,
}

#[function_component(Recent)]
fn recent(props: &RecentProps) -> Html {
    let output = use_load("/history?limit=4".into(), props.revision);
    html! { <section class="recent"><div class="section-head"><h2>{"最近查询"}</h2><a class="icon-btn" href="#history" title="全部查询历史" aria-label="全部查询历史">{icon("arrow-up-right")}</a></div>
    {match output { Load::Pending => html!{<p class="muted">{"正在读取…"}</p>}, Load::Failed(msg) => error_line(&msg),
        Load::Done(data) => if let Some(rows) = data["data"].as_array().filter(|rows| !rows.is_empty()) {
            html!{ <ul class="recent-list">{for rows.iter().map(|row| html!{<li><span class="recent-icon">{icon("clock-history")}</span><div><strong>{text(row,"search_keyword")}</strong><small>{kind_label(&text(row,"search_type"))}{" · "}{text(row,"search_time").split_whitespace().next().unwrap_or("")}</small></div></li>})}</ul> }
        } else { html!{<p class="quiet"><b>{"暂无历史记录"}</b><span>{"开启历史保存后，最近查询会显示在这里。"}</span></p>} }
    }}</section> }
}

#[function_component(Query)]
pub fn query() -> Html {
    let kind = use_state(|| "web".to_owned());
    let black = use_state(|| false);
    let term = use_state(String::new);
    let size = use_state(|| 10_u32);
    let input = use_node_ref();
    let search = use_state(|| None::<Search>);
    let revision = use_state(|| 0_u32);
    let recent = use_state(|| 0_u32);
    let current_kind = format!("{}{}", if *black { "b" } else { "" }, *kind);
    let onsubmit = {
        let (kind, term, size, search, revision, input) = (
            current_kind.clone(),
            term.clone(),
            size.clone(),
            search.clone(),
            revision.clone(),
            input.clone(),
        );
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if term.trim().is_empty() {
                if let Some(field) = input.cast::<HtmlInputElement>() {
                    field.set_custom_validity("请输入查询关键词");
                    field.report_validity();
                }
                return;
            }
            search.set(Some(Search {
                kind: kind.clone(),
                term: term.trim().into(),
                page: 1,
                size: *size,
            }));
            revision.set(*revision + 1);
        })
    };
    let onpage = {
        let search = search.clone();
        Callback::from(move |page| {
            if let Some(mut next) = (*search).clone() {
                next.page = page;
                search.set(Some(next));
            }
        })
    };
    let ondone = {
        let recent = recent.clone();
        Callback::from(move |_| recent.set(*recent + 1))
    };
    let oninput = {
        let term = term.clone();
        Callback::from(move |event: InputEvent| {
            let field = event.target_unchecked_into::<HtmlInputElement>();
            field.set_custom_validity("");
            term.set(field.value());
        })
    };
    let choose_size = {
        let size = size.clone();
        Callback::from(move |event: Event| {
            size.set(
                event
                    .target_unchecked_into::<HtmlSelectElement>()
                    .value()
                    .parse()
                    .unwrap_or(10),
            )
        })
    };
    let modes = [(false, "备案记录"), (true, "违规记录")];
    html! { <><header class="page-head"><div><h1>{"备案查询"}</h1><p>{"网站、应用与小程序的 ICP 备案记录。"}</p></div><a href="/tools#batch" class="secondary">{icon("collection")}{"批量查询"}</a></header>
    <div class="query-grid"><div class="query-main"><form class="search-tool" {onsubmit}>
        <div class="tool-top"><h2>{icon("folder2-open")}{"查询条件"}</h2><div class="mode" role="group" aria-label="记录类型">{for modes.into_iter().map(|(value,label)| {
            let black = black.clone(); html!{ <button type="button" aria-pressed={(*black == value).to_string()} onclick={Callback::from(move |_|black.set(value))}>{label}</button> }
        })}</div></div>
        <fieldset><legend>{"服务类别"}</legend><div class="kinds">{for KINDS.into_iter().map(|(value,label,symbol)| {
            let kind = kind.clone(); html!{ <label class={classes!("kind", (*kind == value).then_some("selected"))}><input type="radio" name="kind" value={value} checked={*kind == value} onchange={Callback::from(move |_|kind.set(value.into()))}/>{icon(symbol)}<span>{label}</span></label> }
        })}</div></fieldset>
        <label class="search-label" for="keyword">{"查询关键词"}</label><div class="search-row"><div class="search-box">{icon("search")}<input ref={input.clone()} id="keyword" type="search" required=true maxlength="256" placeholder={if *kind == "web" {"域名、主办单位或备案号"} else {"服务名称、主办单位或备案号"}} value={(*term).clone()} {oninput}/></div>
        <button class="primary search-go" type="submit">{"查询"}{icon("arrow-right")}</button></div>
        <div class="form-foot"><div class="examples"><span>{"示例"}</span>{for (if *kind == "web" { ["example.com", "京ICP备00000000号"] } else { ["示例应用", "示例科技有限公司"] }).into_iter().map(|example| {
            let term = term.clone(); let input = input.clone(); html!{<button class="sample" type="button" onclick={Callback::from(move |_| {term.set(example.into()); if let Some(field)=input.cast::<HtmlInputElement>() {field.set_custom_validity(""); let _=field.focus();}})}>{example}</button>}
        })}</div>if !*black {<label class="size">{"每页"}<select aria-label="每页条数" onchange={choose_size}>{for [10,20,40].map(|value| html!{<option selected={value == *size} value={value.to_string()}>{value}</option>})}</select></label>}</div>
        </form><section class="results"><div class="section-head"><h2>{"查询结果"}</h2><span class="section-mark"></span></div>
            if let Some(spec) = &*search {<Results search={spec.clone()} revision={*revision} {onpage} {ondone}/>} else {{empty("files", "尚未查询", "查询后，匹配的备案信息将在这里列出。")}}
        </section></div><aside class="query-side"><Recent revision={*recent}/><section class="api-mini"><div class="section-head"><h2>{"接口接入"}</h2>{icon("terminal")}</div>
            <div class="endpoint"><b>{"GET"}</b><code>{format!("/query/{current_kind}")}</code></div><a href="#api">{"查看调用示例"}{icon("arrow-right")}</a></section>
            <a href="#keys" class="side-link">{icon("key")}<span>{"管理 API 密钥"}</span>{icon("chevron-right")}</a></aside></div></> }
}

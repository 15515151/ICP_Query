use crate::common::*;
use crate::query::Records;
use web_sys::HtmlSelectElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
struct DetailProps {
    id: String,
    onclose: Callback<()>,
}

#[function_component(Detail)]
fn detail(props: &DetailProps) -> Html {
    let data = use_load(format!("/history/{}", props.id), 0);
    html! { <Modal title="历史详情" onclose={props.onclose.clone()}>{match data { Load::Pending => html!{<p role="status">{"正在读取…"}</p>}, Load::Failed(msg) => error_line(&msg),
        Load::Done(data) => { let row=&data["data"];html!{<><p>{text(row,"search_keyword")}{" · "}{text(row,"search_time")}{" UTC"}</p><Records kind={text(row,"search_type")} data={row["result_data"].clone()}/></>} }
    }}</Modal> }
}

#[function_component(History)]
pub fn history() -> Html {
    let page = use_state(|| 1_u32);
    let kind = use_state(String::new);
    let revision = use_state(|| 0_u32);
    let detail = use_state(|| None::<String>);
    let loaded = use_load(
        format!(
            "/history?limit=20&offset={}&type={}",
            (*page - 1) * 20,
            *kind
        ),
        *revision,
    );
    let filter = {
        let kind = kind.clone();
        let page = page.clone();
        Callback::from(move |event: Event| {
            kind.set(event.target_unchecked_into::<HtmlSelectElement>().value());
            page.set(1);
        })
    };
    let onpage = {
        let page = page.clone();
        Callback::from(move |value| page.set(value))
    };
    html! {<><header class="page-head"><div><h1>{"查询历史"}</h1><p>{"已保存的查询与当时的结果。"}</p></div><a class="secondary" href="/tools#history">{icon("box-arrow-up-right")}{"导出与清理"}</a></header>
    <div class="section-head ruled"><label class="inline-label">{"服务类别"}<select onchange={filter}><option value="">{"全部类别"}</option>
    {for [false,true].into_iter().flat_map(|black|KINDS.map(move |(slug,_,_)|if black{format!("b{slug}")}else{slug.into()})).map(|slug|html!{<option value={slug.clone()}>{kind_label(&slug)}</option>})}</select></label>
    <button class="icon-btn" title="刷新记录" aria-label="刷新记录" onclick={change(&revision)}>{icon("arrow-clockwise")}</button></div>
    {match loaded { Load::Pending=>html!{<p role="status">{"正在读取历史…"}</p>},Load::Failed(msg)=>error_line(&msg),Load::Done(data)=>{
        let pages=integer(&data,"total",0).div_ceil(20);
        if let Some(rows)=data["data"].as_array().filter(|rows|!rows.is_empty()){html!{<><div class="table-scroll" tabindex="0" aria-label="历史记录"><table><thead><tr>{for ["查询关键词","服务类别","本页记录","保存时间 (UTC)","详情"].map(|name|html!{<th scope="col">{name}</th>})}</tr></thead><tbody>{for rows.iter().map(|row|{
            let open={let detail=detail.clone();let id=text(row,"id");Callback::from(move |_|detail.set(Some(id.clone())))};
            html!{<tr><td><strong>{text(row,"search_keyword")}</strong></td><td>{kind_label(&text(row,"search_type"))}</td><td>{text(row,"result_count")}</td><td>{text(row,"search_time")}</td><td><button class="icon-btn" title="查看详情" aria-label="查看详情" onclick={open}>{icon("eye")}</button></td></tr>}
        })}</tbody></table></div><Pager page={*page} {pages} {onpage}/></>} }else{empty("clock-history","暂无历史记录","当前条件下没有已保存的查询。")}
    }}}if let Some(id)=&*detail { <Detail id={id.clone()} onclose={Callback::from(move |_|detail.set(None))}/> }</>}
}

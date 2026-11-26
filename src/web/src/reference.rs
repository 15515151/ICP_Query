use crate::common::{icon, CopyButton, KINDS};
use yew::prelude::*;

#[function_component(Reference)]
pub fn reference() -> Html {
    let origin = web_sys::window()
        .unwrap()
        .location()
        .origin()
        .unwrap_or_default();
    let sample = format!("curl --get '{origin}/query/web' \\\n  --header \"X-API-Key: $ICP_API_KEY\" \\\n  --data-urlencode 'search=example.com'");
    html! { <><header class="page-head"><div><h1>{"接口文档"}</h1><p>{"HTTP 查询接口"}</p></div><a class="secondary" href="#keys">{icon("key")}{"管理密钥"}</a></header>
    <article class="reference"><section><h2>{"发起查询"}</h2><p>{"在请求头使用 X-API-Key，也可以使用 Authorization: Bearer。密钥仅能调用 GET 或 POST /query/{type}，不能访问批量任务、配置或历史。"}</p>
        <div class="code-example"><div><span>{"Shell"}</span><CopyButton value={sample.clone()}/></div><pre><code>{sample}</code></pre></div>
        <p>{"POST 使用 application/json。search 必填；普通备案查询还可传 pageNum 和 pageSize。"}</p></section>
    <section><h2>{"服务类别"}</h2><div class="table-scroll"><table><thead><tr><th>{"服务"}</th><th>{"备案记录"}</th><th>{"违规记录"}</th></tr></thead><tbody>{for KINDS.map(|(slug,name,_)|html!{<tr><td>{name}</td><td><code>{slug}</code></td><td><code>{format!("b{slug}")}</code></td></tr>})}</tbody></table></div></section>
    <section><h2>{"限流与错误"}</h2><p>{"每把密钥同时受分钟和日额度限制。日额度在北京时间 00:00 重置。已放行的请求即使查询失败也会计数；被限流的请求不扣减任何额度。"}</p>
        <dl class="codes">{for [("401","密钥无效、已停用或被撤销。"),("403","此接口不接受密钥，或服务未启用密钥认证。"),("429","分钟或日额度已用尽，按 Retry-After 秒数等待。")].map(|(code,msg)|html!{<><dt>{code}</dt><dd>{msg}</dd></>})}</dl>
        <p>{"X-RateLimit-Limit、X-RateLimit-Remaining、X-RateLimit-Reset 返回分钟限额、剩余次数、重置时间（Unix 秒）。日额度对应 X-RateLimit-Daily-Limit、X-RateLimit-Daily-Remaining、X-RateLimit-Daily-Reset。"}</p></section></article></> }
}

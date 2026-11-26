<p align="center">
  <h1 align="center">ICP_Query</h1>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/python-3.11-blue?style=flat-square" alt="Python Version"/>
  <a href="https://github.com/15515151/ICP_Query/releases">
    <img src="https://img.shields.io/github/v/tag/15515151/ICP_Query?label=version&style=flat-square&sort=semver" alt="Latest Version"/>
  </a>
  <a href="https://github.com/15515151/ICP_Query/releases">
    <img src="https://img.shields.io/github/downloads/15515151/ICP_Query/total?style=flat-square" alt="GitHub Downloads"/>
  </a>
  <a href="https://github.com/15515151/ICP_Query/pkgs/container/icp_query">
    <img src="https://img.shields.io/badge/container-GHCR-2f363d?logo=github&style=flat-square" alt="GHCR 容器镜像"/>
  </a>
</p>

> **注意：** 开源目的仅学习交流逆向与验证码识别技术使用

## 📋 关于本项目

- ✅ ICP备案查询，基于Python，全异步构建的高性能ICP查询模块，支持分页查询
- ✅ 直接从工业和信息化部政务服务平台抓取实时数据，支持Web、APP、小程序、快应用名称查询
- ✅ 支持根据备案号查询，支持根据企业名称查询，支持违法违规域名、APP查询
- ✅ 提供简单易用的高性能接口以及发行版程序
- ✅ 自定义配置，适配多种代理和免代理方式，[学习如何自定义配置以及代理](自定义配置.md)
- ✅ 内置webui，默认开启，浏览器访问 [http://127.0.0.1:16181](http://127.0.0.1:16181) 即可
- ✅ AMD 9600X 处理器平均识别仅需0.09s，支持模型加速

## 🎯 验证码识别效果（已适配最新滑块）
<div align="center">
  <img width="500" height="240" alt="image" src="https://github.com/user-attachments/assets/7acf9a45-c947-4dd0-9185-839e43b4483f" />
  <img width="500" height="240" alt="image" src="https://github.com/user-attachments/assets/e5fc2452-8d32-408d-adcd-f62f5c1bdc7f" />
  <img width="500" height="240" alt="image" src="https://github.com/user-attachments/assets/7cbfad57-186b-493c-8461-8475eca126ad" />
  <img width="500" height="240" alt="image" src="https://github.com/user-attachments/assets/b83f3238-b2e3-4f19-894c-015fd694a09d" />
</div>



## 🚀 部署方式

### GHCR 镜像部署

[本 fork 的 GHCR 镜像及版本](https://github.com/15515151/ICP_Query/pkgs/container/icp_query)包含 Python 服务和 WebAssembly 工作台。首次发布成功后即可拉取：

```shell
docker pull ghcr.io/15515151/icp_query:latest
docker run -d --name ymicp -p 127.0.0.1:16181:16181 ghcr.io/15515151/icp_query:latest
```

访问 [http://127.0.0.1:16181](http://127.0.0.1:16181)。示例只向本机开放；公网部署请先启用账号鉴权。需要固定版本时，使用对应 Release 中的 `docker pull` 命令，不要使用 `latest`。

### 本地部署（可执行文件，Rust）

- [从本 fork 的 Releases 下载可执行文件](https://github.com/15515151/ICP_Query/releases)（仅提供 Rust 版 `icpApi-rs` 的 Linux/Windows 二进制）

### 源码部署（Python）

```shell
git clone https://github.com/15515151/ICP_Query.git
cd ICP_Query
uv init
uv venv --python 3.11
uv pip install -r src/python/requirements.txt
# 在仓库根目录运行（自动读取根目录 config.yml / templates / static）
uv run python src/python/icpApi.py
```

### 源码部署（Rust）

```shell
cd src/rust
cargo run --release
```

Release 产物：仅 Rust 版 `ymicp-*-amd64-rs.{tar.gz,zip}`（可执行文件 `icpApi-rs` / `icpApi-rs.exe`）。Python 版不再提供预编译二进制，请使用 Docker 镜像或源码部署。

### 从自己的 fork 发布

1. 打开 fork 的 [Actions](https://github.com/15515151/ICP_Query/actions)，若提示未启用，先启用工作流。CI 使用 GitHub 自动提供的 `GITHUB_TOKEN`，不需要另建令牌或配置镜像仓库密码。
2. 确认 `origin` 指向自己的 fork，且要发布的提交已包含新工作流。在该提交上创建并推送一个未使用的 `v*` 标签，例如：

   ```shell
   git tag v0.7.7
   git push origin v0.7.7
   ```

3. [Release 工作流](.github/workflows/docker-publish.yml) 会发布 `ghcr.io/<owner>/<repo>:<版本标签>` 和 `:latest`，并在当前仓库创建带 Linux、Windows 压缩包的 GitHub Release。镜像路径自动转为小写，再次 fork 或改仓库名不需要改 CI。普通分支推送不会发版。

首次发布后，如需让用户免登录拉取，请在 **Packages → icp_query → Package settings** 将可见性设为 **Public**；公开仓库不代表容器包已公开。如果已有同名包且推送提示 `permission_denied`，在包设置的 **Manage Actions access** 中授予当前仓库 **Write** 权限。

## 🔐 账号登录（公网部署）

对应[上游 Issue #40](https://github.com/HG-ha/ICP_Query/issues/40)。出口 IP 变动时可用账号密码保护 Web UI 与 API。

在 `config.yml` 中：

```yaml
auth:
  enable: true          # 公网务必改为 true
  secret: change-me     # 请修改为随机字符串
  session_hours: 72
  users:
  - username: admin
    password: admin123  # 首次可用明文；保存配置后自动变为 sha256$...
```

- 登录：`POST /api/auth/login`，或打开 Web UI 登录页
- API：Cookie `ymicp_session` 或头 `Authorization: Bearer <token>`
- 默认 `enable: false`，行为与旧版兼容

### API 密钥与按密钥限流

1. 在实际加载的 `config.yml` 中启用 `auth.enable`，更换默认账号密码，并将 `auth.secret` 设为随机值（可用 `python -c "import secrets; print(secrets.token_hex(32))"` 生成）。重启服务后登录工作台。
2. 打开 **API 密钥 → 创建密钥**。为每个调用方分别命名，设置每分钟限额（1–600）和每日限额（1–864000，默认 1000）。完整密钥只在创建成功时显示一次；服务端仅保存摘要与显示前缀。
3. 调用方将密钥保存在环境变量 `ICP_API_KEY` 中，通过请求头传递，不要放在 URL 或公开网页代码里。公网请使用 HTTPS。

```powershell
curl.exe --get 'http://127.0.0.1:16181/query/web' --header "X-API-Key: $env:ICP_API_KEY" --data-urlencode 'search=example.com'
```

- 查询支持 `X-API-Key` 或 `Authorization: Bearer <API_KEY>`。`GET` 和 JSON `POST` 共用该密钥的额度，八种查询类型也共用额度。密钥不能访问历史、批量任务、配置、日志或管理其他密钥，也不能指定代理。
- 分钟额度按自然分钟重置，每日额度按**北京时间 00:00（UTC+8）**重置，与服务器所在时区无关。放行请求时在同一事务中扣减两项额度（即使查询未命中或上游失败）。任一不足返回 **HTTP 429**，不消耗另一项；`Retry-After` 表示两项都可用前需要等待的秒数。
- `X-RateLimit-Limit`、`X-RateLimit-Remaining`、`X-RateLimit-Reset` 分别返回分钟限额、剩余次数、重置时刻（Unix 秒）；对应的日额度响应头为 `X-RateLimit-Daily-Limit`、`X-RateLimit-Daily-Remaining`、`X-RateLimit-Daily-Reset`。密钥无效、停用或撤销后查询返回 **401**。
- 管理列表显示今日用量、日余额、累计调用和最后使用时间。修改额度、停用、重新启用或撤销立即生效，不清零计数。旧版仅有分钟额度的密钥自动迁移为每日 1000 次；日用量从升级时开始计数，累计与分钟用量保留。
- 密钥与计数存放于服务工作目录的 `icp_history.db`，重启不会清零。Python 与 Rust 使用同一张表；共用同一本地 SQLite 文件的进程共用额度。容器部署需持久化数据库；不同数据库的副本**不会**合并计数。
- `auth.enable: false` 仍是旧版开放模式：匿名单次查询不受密钥配额约束，不能创建或使用密钥。默认签名密钥也不能用于密钥服务。账号会话不扣 API 密钥额度。独立 MCP 服务不经过 HTTP 查询鉴权中间件，请勿将其端口直接对公网开放。

账号会话可调用以下管理端点；切勿把管理账号的会话 token 当成查询 API 密钥分发：

| 方法 | 路径 | 内容 |
|------|------|------|
| `GET` | `/api/keys` | 当前账号的密钥元数据，不含完整密钥或摘要 |
| `POST` | `/api/keys` | JSON `{"name":"报表服务","rpm":30,"daily_limit":1000}`，返回 `201` 及 `data.id`、`data.key` |
| `PUT` | `/api/keys/{id}` | JSON `{"name":"报表服务","rpm":15,"daily_limit":300,"enabled":false}`；省略 `daily_limit` 则保留原值 |
| `DELETE` | `/api/keys/{id}` | 永久撤销 |

### WebAssembly 工作台

主页 `/` 使用 Rust/Yew 编译的 WebAssembly，包含分类查询、分页结果、历史快照、密钥管理与接口文档。批量任务、日志、导出和高级配置仍可从 `/tools` 打开。前端资源由本机提供，不需要 CDN 或 Node.js；现有 Docker 和 Release 打包流程会带上 `static/wasm`。

修改 `src/web` 中的 Rust 前端后，在仓库根目录重新构建：

```shell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.128 --locked
python src/web/build.py
```

启动后端即可使用仓库中的预构建产物。若反向代理自行提供静态资源，请确保 `.wasm` 的 MIME 类型为 `application/wasm`。

## 🧩 MCP 服务

对应[上游 Issue #42](https://github.com/HG-ha/ICP_Query/issues/42)。Python 与 Rust 均提供相同工具：`icp_query`（type/search/page_num/page_size）、`icp_query_types`。

**stdio（Claude Desktop / Cursor 推荐）：**

```shell
# Python（源码部署）
python src/python/icpApi.py --mcp
# 也可：python src/python/mcp_server.py

# Rust（Release 二进制或源码）
./icpApi-rs --mcp
# 或：cargo run --release -- --mcp
```

Claude Desktop 示例（`claude_desktop_config.json`）：

```json
{
  "mcpServers": {
    "icp-query": {
      "command": "python",
      "args": ["H:/path/to/ICP_Query/src/python/icpApi.py", "--mcp"]
    },
    "icp-query-rs": {
      "command": "H:/path/to/icpApi-rs",
      "args": ["--mcp"]
    }
  }
}
```

**Streamable HTTP（可选，两端一致）：**

```yaml
mcp:
  enable: true
  port: 16182
```

主服务启动时会在独立端口监听 `/mcp`。也可单独启动：

```shell
./icpApi-rs --mcp-http
# Python 源码：python src/python/icpApi.py --mcp-http
```

→ `http://127.0.0.1:16182/mcp`

## 📱 Android 运行示例

  我们提供了一个在 Android 设备上运行 ICP 查询的示例项目：

- [📲 ICP-for-Android](https://github.com/HG-ha/ICP-for-Android) - 在 Android 设备上使用 Python + ONNX Runtime 进行界面绘制和模型推理

## 💻 使用方法

### 使用查询模块

```python
import asyncio
from ymicp import beian

async def main(name):
    icp = beian()
    query = await icp.ymApp(name)
    print(query)

asyncio.run(main("微信"))
```

### 🔍使用icpApi查询接口

#### 支持八种类型查询：

| 类型 | 说明 |
|------|------|
| `web` | 网站 |
| `app` | APP |
| `mapp` | 小程序 |
| `kapp` | 快应用 |
| `bweb` | 违法违规网站 |
| `bapp` | 违法违规APP |
| `bmapp` | 违法违规小程序 |
| `bkapp` | 违法违规快应用 |

#### 示例请求

##### GET请求

- **URL格式**: `http://0.0.0.0:16181/query/{type}?search={name}`
  
- **示例1**: 查询域名 `baidu.com` 备案信息
  ```
  curl http://127.0.0.1:16181/query/web?search=baidu.com
  ```

- **示例2**: 根据网站的备案号 `京ICP证030173号` 查询备案信息
  ```
  curl http://127.0.0.1:16181/query/web?search=京ICP证030173号
  ```

- **示例3**: 根据企业名称查询备案信息
  ```
  curl http://127.0.0.1:16181/query/web?search=深圳市腾讯计算机系统有限公司
  ```

- **示例4**: 根据企业名称查询备案信息，每页20条数据，查询第3页
  ```
  curl http://127.0.0.1:16181/query/web?search=深圳市腾讯计算机系统有限公司&pageNum=3&pageSize=20
  ```

## 📊 响应参数说明

| 参数 | 说明 |
|------|------|
| lastPage | 据查询数量有多少页 |
| pages | 据查询数量有多少页 |
| pageSize | 每页几条数据 |
| pageNum | 第几页 |
| nextPage | 下一页的页面序号 |
| total | 据查询数量有多少页 |
| domain | 备案的域名 |
| domainId | 域名id |
| limitAccess | 是否限制接入 |
| mainLicence | ICP备案主体许可证号 |
| natureName | 主办单位性质 |
| serviceLicence | ICP备案服务许可证号 |
| unitName | 主办单位名称 |
| updateRecordTime | 审核通过日期 |
| contentTypeName | 服务前置审批项 |
| cityId | 城市ID |
| countyId | 区县ID |
| contentTypeName | 内容类型 |
| mainUnitAddress | 主体地址 |
| serviceName | 服务名称(APP、小程序或快应用名称) |
| version | 服务版本 |
| blackListLevel | 威胁等级，表示是否为违法违规应用，目前获得的等级为2时，表示暂无违法违规信息 |

## 🔗 其他资源

- [🔍 镜芯API](https://api2.wer.plus/)
- [☁️ 林枫云_站长首选云服务器](https://www.dkdun.cn/)
- [🌐 在线查询ICP备案](https://icp.show)
- [🌐 Ant Ping 一站式网络检测工具](https://antping.com/)
- [💬 交流群 1029212047](https://qm.qq.com/q/gHf7f0R3zy)
## ⭐ Star History

[![Star History Chart](https://api.star-history.com/svg?repos=15515151/ICP_Query&type=Date)](https://star-history.com/#15515151/ICP_Query&Date)

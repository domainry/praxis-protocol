# praxis-protocol

`praxis-protocol` 是 Praxis Coding 跨进程与平台管理端安全契约的单一事实源。仓库只提供版本化 Rust 类型、JSON Schema、TypeScript 类型、Go 消费包和协议检查工具，不实现调度、容器、数据库、认证、中间件或 Agent 业务。

## v9 运行模型

- `RuntimeOwnerKey` 是 Control 为 `tenant + user + execution_profile` 派生的不透明稳定键。Node 只按这个键隔离 Volume、Network、Lease 和 Snapshot，不接收或解释 Tenant/User 明文。
- 一个 Owner 同一时刻只有一个可写 User Runtime；`RuntimeId` 表示可销毁的物理实例，`RuntimeLease` 使用 fencing token 防止旧 Node 或旧实例继续写入。
- 一个 User Runtime 可以承载多个 `Workspace`。Workspace 是 `/workspaces` 下的逻辑代码目录、Session 和 Event Log 边界，不再拥有容器、Volume 或 Node Lease。
- Runtime 启动 Bootstrap 只包含一次性 HTTP Access Secret、Runtime/Owner 身份和一次性 Runtime Identity Bootstrap，不包含 Workspace、Repository、Coding Agent、Model、Guard、Usage、Code Event 或任何 Provider/Git Credential。
- Runtime Ready 后，Control 通过强类型 `RuntimeWorkspaceCommand::Ensure` 写入某个 Workspace 的非敏感、版本化策略。不同 Workspace 可以使用不同 Coding Agent、Model Route、Repository Broker Route 和目录配额；请求不能指定宿主机路径。Repository Route 只包含 Broker Origin、Repository Binding ID/Revision、Checkout Revision 和访问模式，不包含上游 URL、用户名、密码、Secret Reference 或 Provider Token。
- `RuntimeWorkspacePolicy` 使用互斥的 External Agent 与 Native Model 合同。External Agent 不依赖 Gateway、Model Connection 或 Secret；Native Model 只携带 Gateway Origin、Route Key/Revision、Invocation Protocol 和非敏感能力，不携带 Upstream、Provider Model、Credential、Pricing、Usage Token 或任意参数字典。模型 Provider Token 只能由 Runtime 外的可信 Gateway 使用；私有 Git 必须走独立 Git Broker 的短期仓库能力。
- `RuntimeProfile` 由 Control 配置 Runtime CPU、Memory、Owner Volume、PID 和 Idle Timeout。Environment/Workspace 只引用 `execution_profile`，不能自带 Docker 参数、Image、HostPath 或 Docker Socket。
- Snapshot 和 Migration 作用于整个 Runtime Owner Volume，并绑定 `RuntimeOwnerKey + RuntimeId + Fencing + SafeCheckpoint`；Workspace 删除只删除自己的目录，不能顺带删除其他 Workspace 或 User Runtime。Snapshot 上传只能使用单 Node、单 Runtime、单 Snapshot、单用途、短 TTL、单次消费的 Artifact Upload Capability；Node 不接收 Bucket、云账号、对象存储凭据或可复用上传地址。
- `SafeCheckpoint` 是 Runtime 在所有 Workspace 都没有活跃 Run、状态已持久化后生成的不透明检查点。Node 不解释 Agent Event Sequence，也不保存 Prompt、代码或工具结果。
- `WorkspaceActivity` 必须返回 Runtime 持久化的 `lastActivityAt`。Control 只能在 `activeRuns == 0` 且该时间超过配置的 `idleTimeout` 后关停 Runtime，不能用 Control 数据库更新时间或查询时间猜测用户活动。
- Relay 使用 Identity 签发的互斥 Connection Ticket；Node Tunnel 与 Client Proxy 绑定 Tenant、User、Node、Runtime、Route、Authorization Revision、Purpose 和短 TTL。协议没有 Node 级共享 Relay HMAC。
- Runtime Principal 使用 DPoP；Runtime 私钥在容器内生成且永不进入协议、日志、环境变量或用户 Volume。Token/Bootstrap 的 `Debug` 实现固定脱敏。
- Control 下发给 Node 的整份 Heartbeat Response 使用独立 Ed25519 Command Key 签名，精确绑定目标 Node、Heartbeat Sequence、短有效期和全部强类型命令。Node 在递增本地序号或执行任何 Runtime/Relay/Snapshot 指令前离线验签；Enrollment HMAC 和 Node Heartbeat Key 不能代替 Control Command Key。

## 安全边界

- 所有含策略的对象使用强类型和 Unknown Field 拒绝，模型输出、Prompt、Repository 内容和 Tool Result 不能扩展 Principal、Scope、Route 或 Credential。
- 协议不提供 Secret Value、平台 Service Token、云厂商 Credential、Kubernetes Token、Provider Token、Git PAT 或任意环境变量透传字段。
- Node 生命周期命令只能表达固定 Runtime Spec、Owner Lease 和 Identity Bootstrap；不能表达 HostPath、Privileged、Host Network/PID/IPC、Device 或 Capability。
- Workspace 文件、Diff、Git、Terminal、Run、Approval 和 Event DTO 始终绑定 `WorkspaceId`；Runtime 生命周期、Volume、Snapshot 和 Migration 始终绑定 `RuntimeOwnerKey`。两种边界不能互换。
- Node 注册与 Heartbeat 使用 `praxis-node-enrollment-v1` / `praxis-node-proof-v1` 域分离签名载荷；Control 下行命令使用 `praxis-control-node-command-v1` 和只含公钥的 `praxis-control-command-trust-bundle-v1`；Relay、Runtime 和 Service Principal 使用各自独立 Audience、Type 和 Purpose。
- Ready Runtime 必须在签名 Heartbeat 内携带 `RuntimeLaunchReceipt`；Receipt 只包含 Docker inspect 得到的 Workload、Owner Volume、隔离 Network、启动时间和批准的 Image/安全/网络修订，不包含 Token、Endpoint、Prompt、代码或用户内容。
- `ManagementEndpointSecurityPolicy` 是管理端路由的跨语言声明契约：每条路由必须固定 Audience、精确权限、凭证模式、CORS/CSRF、请求体及字段语义、幂等、版本前置条件、限流和审计事件。注册表拒绝空策略、重复 Policy ID 和重复 `Method + Path` 所有权；具体鉴权、输入处理和审计仍由各服务通过正式依赖实现，协议包不把安全判断下沉到前端。
- Go Module 的 `managementhttp` 子包把该声明落实为 fail-closed 路由注册、Exact-Origin/Preflight、Bearer/Cookie/CSRF 请求形状、安全响应头和严格 JSON/字段语义校验。写策略可明确声明严格 JSON Body 或无 Body Action；无 Body Action 会拒绝任何 Content-Type/Body，并从 Preflight Allowlist 中移除 Content-Type。所有策略必须绑定 Handler 后才能取得可服务的 Handler；签名验 Token、在线 Reauthorization、Tenant/Data Scope、Rate Limit、Idempotency Receipt 和 Audit Persistence 仍由 Source Owner 组合正式 Identity Middleware 与自己的领域端口完成。
- Rust `management_axum` 模块通过 `management-axum` Feature 提供与 Go 等价的 Axum Registry 和请求执行链。Registry 只从正式策略生成 Method/Path/OPTIONS 路由，缺少或重复 Handler 绑定时拒绝完成；它统一执行 Exact-Origin/Preflight、Bearer/Cookie/CSRF 请求形状、Query/Body/Idempotency/If-Match、安全响应头、Duplicate JSON 和逐字段内容语义。Source Owner 继续负责真实 Identity、Tenant/Data Scope、Reauthorization、数据库限流、领域幂等和审计持久化。
- 管理字段策略支持受限 JSON Pointer 数组通配段 `/*/`，用于声明规则列表等重复 DTO 的字符串语义；通配段只匹配规范十进制数组下标，不匹配任意对象键。末尾 `/**` 只匹配已声明子树中的递归字符串叶子，用于有深度上限且由领域语法复核的 Query/Condition DSL，不能出现在中间段或扩大到兄弟字段。每个实际字符串必须且只能命中一条字段策略，未声明或歧义匹配均 fail closed。`Code/Template/Query/Secret` 不做 XSS 清洗，`PlainText` 继续拒绝控制字符与 Markup。

## 单一事实源

Rust 类型是协议源文件：

- `src/*.rs`：公共 Wire Types。
- `schemas/v9/*.schema.json`：当前 v9 Rust 类型生成的 JSON Schema。
- `packages/typescript/src/generated.ts`：同源生成的 TypeScript 类型。
- `go`：独立发布为 `github.com/domainry/praxis-protocol/go/v9` 的 Go Module；版本常量和 Runtime 路径由同一生成入口写入，安全敏感 tagged union 使用私有载荷与严格 JSON 解码，调用方不能构造任意命令字段。
- `go/managementhttp`：共享 Go 管理端 HTTP 执行包；只消费正式策略类型，不依赖具体 Identity/数据库/业务 Handler，也不处理 Prompt、代码、Diff、工具结果或 Provider Payload。
- `management_axum`：共享 Rust/Axum 管理端 HTTP 执行模块；只在启用 `management-axum` Feature 时编译，不依赖具体 Identity、数据库或业务 Handler。
- `fixtures/management-security-policy-v1.json`：Rust 与 Go 共用的管理端安全策略有效性样例，防止不同语言实现产生相反判定。
- `fixtures/management-http-conformance-v2.json`：Go 与 Rust/Axum 共用的管理端 HTTP 执行夹具；同一组策略和请求必须得到完全相同的状态码、单一稳定错误对象、基础安全响应头和 CORS Header。样例覆盖错误 Method、Origin/null/后缀伪造、Bearer/Cookie 混用、重复 Authorization、Tenant 自报 Header/Query、幂等、严格 JSON、PlainText/URL 拒绝、Code 原样通过以及 Session-bound CSRF/Preflight。

生成并检查：

```bash
cargo run --features codegen --bin generate
cargo run --features codegen --bin generate -- --check
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cd go && go test ./...
```

v9 在 v8 Runtime Activity 合同上增加单对象 Artifact Upload Capability 与带 Fencing 的 Snapshot Receipt。系统尚未上线，因此不做 v8/v9 双读、兼容或迁移；消费者必须通过包依赖整体切换，不得使用 path dependency、`replace`、vendor 或复制协议源码假接线。

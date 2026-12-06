# domainry-code-protocol

`domainry-code-protocol` 是 Domainry 编码环境的公共协议仓库。它只提供版本化类型、JSON Schema、Rust/TypeScript 包和生成/兼容性工具，不包含调度、容器、数据库、认证或 Agent 业务实现。

## 协议边界

- `Workspace` 是稳定的逻辑开发电脑身份，`Runtime` 是可销毁实例。
- 一个 Workspace 的写租约由 `RuntimeLease` 和单调递增的 fencing token 表达。
- Run 不依附客户端连接；Desktop、Mobile、Web 通过同一条 `WorkspaceEvent` 流恢复状态。
- Runtime 内只运行一个 Goose 服务，固定工作目录 `/workspace`，固定内部端口 `3000`。
- `EnvironmentBlueprint` 冻结现成外部 Coding Agent Provider 与执行模式；`RuntimeModelRoute` 独立冻结底层模型 Provider、模型、Secret Reference 和计费参数。两者不能混为一个 Provider，也不在 Domainry 内实现第二套 Coding Agent。
- Control 到 Node 的 Runtime 启动策略只携带 Git Secret Reference；Node 到 Runtime 的一次性 Bootstrap 才携带受 Host Scope 约束的 HTTPS Git 凭据值，二者使用不同类型，避免 Secret Value 进入公开协议面。
- 文件、Diff、Git 状态和终端协议只描述 Runtime 内的 `/workspace`，不接受宿主机路径。
- 迁移只传输安全检查点生成的 Snapshot，不表达热迁移 Shell 进程。
- ACP 的 Session Update 作为标准协议负载封装在 `AgentSessionUpdate` 中；生命周期和审批事件仍使用强类型结构。
- Node 注册和 Heartbeat 使用协议定义的确定性签名负载，Control 以首次登记的 Ed25519 公钥校验 Node 身份。
- 设备配对和可信审批使用独立的 Ed25519 签名负载；普通 Runtime 访问票据不表达设备可信状态。
- Relay 票据分别限定 Node 或 Client audience；Client 票据同时绑定 `node_id`、`workspace_id`、`runtime_id` 和过期时间。Relay 隧道消息只承载路由标识与密文，不把 HTTP/ACP 业务内容放进控制协议。
- `RuntimeConversationAccess` 只能从独立的 Workspace Conversation Context 端点取得：Control 用 Ed25519 私钥签发短期、一次性身份上下文，绑定 context ID、tenant、organization、sender、role、授权版本、Capability 快照、Workspace 和 source；Node/Runtime 只有公钥，Runtime 在 SQLite 中唯一消费 context ID。人类消息必须携带 Console 已核验的 Desktop/Web/Mobile 设备断言，服务消息必须携带与设备断言互斥的 Runtime/Agent/Automation/Integration 服务断言，不能在请求正文中自报来源。它不再混入普通 `WorkspaceConnection`，必须单独通过 `code.agent.prompt` 授权。

## 单一事实源

Rust 类型是协议的源文件：

- `src/*.rs`：公共 wire types。
- `schemas/v2/*.schema.json`：由 Rust 类型生成的 JSON Schema。
- `packages/typescript/src/generated.ts`：由同一批 Rust 类型生成的 TypeScript 类型。
- `compatibility/v2/*.schema.json`：v2 兼容性基线，生成器不会覆盖。

生成：

```bash
cargo run --features codegen --bin generate
```

检查生成物是否最新：

```bash
cargo run --features codegen --bin generate -- --check
```

检查当前 v2 是否破坏兼容性：

```bash
cargo run --bin check-compatibility
```

兼容性检查允许增加非必填对象字段和新的 `$defs`，但会拒绝删除或改变已有字段、必填集合、枚举/联合分支以及校验约束。当前未上线阶段直接收敛唯一 v2 契约，破坏性收敛同时更新开发基线，不保留旧字段、双写或迁移逻辑；第一次对外发布并冻结兼容承诺后，破坏性修改必须新增下一主版本。


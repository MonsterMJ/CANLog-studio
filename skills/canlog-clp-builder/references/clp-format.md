# CANLog Studio .clp 工程配置格式

`.clp` 是 CANLog Studio 的工程配置文件，UTF-8（建议无 BOM）JSON 文本。它说明日志文件的通道如何对应到总线、总线类型以及解码用的 DBC；可选的 `can_tp` 用于配置 ISO 15765-2（CAN-TP）诊断 ID 以便 Trace 重组多帧；可选的 `graph_configs` 由应用 Graphics 保存。

## 结构

```json
{
  "name": "DemoVehicle",
  "buses": [
    {
      "name": "Powertrain",
      "channel": 1,
      "kind": "CanFd",
      "dbc": "powertrain.dbc"
    },
    {
      "name": "Body",
      "channel": 2,
      "kind": "Can",
      "dbc": "body.dbc"
    }
  ],
  "can_tp": [
    {
      "enabled": true,
      "name": "诊断节点 A",
      "channel": 1,
      "extended": false,
      "groups": [
        { "req_id": 2016, "resp_id": 2024, "func_id": 2015 },
        { "req_id": 2017, "resp_id": 2025 }
      ]
    }
  ]
}
```

| 字段 | 类型 | 说明 |
|---|---|---|
| `name` | string | 工程名称，显示在工程窗口与标题栏 |
| `buses` | array | 总线列表；保存时按 `channel` 升序 |
| `buses[].name` | string | 总线名称（如 `Powertrain`、`EthApp`）；建议全工程唯一 |
| `buses[].channel` | int（1..64） | 通道号，必须与日志中的通道号一致 |
| `buses[].kind` | string | `Can`、`CanFd`、`Eth` 三选一，大小写敏感 |
| `buses[].dbc` | string 或 null | DBC 路径；`Eth` 必须为 `null` |
| `can_tp` | array（可选） | CAN-TP 诊断配置列表；为空或省略时不写入文件 |
| `can_tp[].enabled` | bool（可选，默认 `true`） | 是否启用该条配置；禁用的配置在 Trace 分析时跳过，但仍需通过校验 |
| `can_tp[].name` | string（可选） | 配置名称；留空时应用显示为 `CAN-TP n`（按顺序） |
| `can_tp[].channel` | int（可选，默认 1，范围 1..64） | 诊断报文所在通道号，应对应日志中的 CH 号 |
| `can_tp[].extended` | bool（可选，默认 `false`） | `false` = 11 位标准帧，`true` = 29 位扩展帧 |
| `can_tp[].groups` | array（1..3 组） | 请求/响应 ID 组，至少 1 组；应用内每条配置最多 3 组 |
| `can_tp[].groups[].req_id` | int | 请求 ID（十进制的 JSON 整数），不能为 0 |
| `can_tp[].groups[].resp_id` | int | 响应 ID（十进制的 JSON 整数），不能为 0，且不能等于 `req_id` |
| `can_tp[].groups[].func_id` | int（可选） | 功能寻址 ID；省略即不填。不能为 0，不能等于本组请求/响应 ID |
| `graph_configs` | array（可选） | 应用 Graphics 曲线配置，由应用保存；脚本原样保留，不手工编辑 |

> `.clp` 中的 CAN-TP ID 是 **十进制 JSON 整数**。例如 `0x7E0` 写 `2016`、`0x18DA10F1` 写 `416944369`。这与应用界面输入框（按十六进制解析，`0x` 可省）不同。
>
> `can_tp` 中 ID 的实际范围由 `extended` 决定：11 位标准帧为 `1..0x7FF`（≤ `2047`），29 位扩展帧为 `1..0x1FFFFFFF`（≤ `536870911`）。

## 通道号规则

- 通道号从 1 开始，与日志文件中的通道号直接对应，**没有 +1 偏移**：
  - ASC：首列 `Ch` 值即通道号（`Ch=1` → `channel: 1`）。
  - BLF：使用帧负载里的通道号。
  - PCAP：使用接口号 + 1。
- **CAN 与 CAN FD 共用一套通道空间**：CAN 的 CH1 与 CAN FD 的 CH1 冲突。
- **ETH 使用独立通道空间**：可以与 CAN 同号（如 CAN CH1 + ETH CH1 合法）。
- 重复判定键为 `(channel, kind == "Eth")`；两个 ETH 同通道、或 CAN/CAN FD 同通道均为错误。
- 未在工程中配置的通道，Trace 仍会显示帧，只是没有总线名和 DBC 解码。

## DBC 路径规则

- 相对路径相对于 `.clp` 文件所在目录解析，使用 `/` 分隔（如 `powertrain.dbc`、`dbc/powertrain.dbc`）。
- 也可以是绝对路径（如 `C:/proj/dbc/powertrain.dbc`），但拷贝工程到其他电脑后会失效，不推荐。
- `Eth` 总线不需要 DBC，`dbc` 写 `null`。
- 路径填写必须与实际文件位置一致，且大小写以 Windows 文件系统为准。

## 类型判断

- 矩阵 / 日志标明 CAN FD（25/64 字节帧、FD 标志）→ `CanFd`；经典 CAN（≤8 字节）→ `Can`。
- 以太网流量（PCAP、BLF Ethernet 帧，MAC / IP 字段）→ `Eth`，不绑定 DBC。
- 拿不准时按矩阵中的网络类型列取值，仍不确定则询问用户。

## CAN-TP 规则

- `can_tp` 可省略，省略或空数组时 Trace 不显示 CAN-TP 标记；没有任何诊断 ID 时不要臆造该字段。
- 每条配置内部按 `groups` 顺序解析；第 1 组必填，其余组可留空（但 JSON 中建议直接省略空组）。
- **同一通道内（不分标准/扩展寻址）**：
  - 任意两条配置/任意两组之间，请求 ID 与响应 ID 均不得重复；
  - 功能寻址 ID 不得与任何请求/响应 ID 冲突（即使来自同组或另一条配置）；
  - 功能寻址 ID 可以被多组、多条配置共用（例如多组共用一个广播请求 ID）；
  - 禁用（`enabled: false`）的配置同样必须满足以上唯一性与范围规则。
- `req_id` 与 `resp_id` 必须同时提供且非零；两个字段都省略的组视为空组，第 1 组为空会导致校验失败。
- 校验不强制要求 `can_tp[].channel` 出现在 `buses` 中；若该通道没有对应的 `Can` / `CanFd` 总线，技能脚本会给出警告，请确认日志中该通道确实承载 CAN-TP 报文。
- 匹配键为 `(通道, 是否扩展帧, CAN ID)`：11 位标准帧与 29 位扩展帧即使数值相同也互不干扰；同一通道可同时配置标准帧与扩展帧诊断链路（但所有 ID 仍需满足同通道唯一规则）。
- 应用按帧内容识别 SF（单帧）、FF（首帧）、CF（连续帧）、FC（流控帧）并重组多帧：请求方向与响应方向各自按 ID 关联；带 `func_id` 的广播帧按请求侧处理并标记为功能寻址；孤立 CF 显示 `CF 孤立`，不完整传输显示 `未完成`。
- 时间戳相同的同一 CAN ID 出现多帧时，信号/曲线采样每信号取首帧（该规则属于日志解析，与 CAN-TP 配置无关）。

## `graph_configs` 说明

- 可选的 JSON 数组，由 CANLog Studio 的 Graphics 页面保存工程时写入；元素是应用内部曲线配置对象，格式可能随版本扩展。
- 技能脚本不生成、不解析内部结构，只校验它必须是数组（若存在），并在使用 `--spec` 生成 `.clp` 时原样保留。
- 手工编辑 `.clp` 时建议保留原 `graph_configs` 不变，不要删除或改为非数组。

## 校验清单

1. 文件为合法 JSON，UTF-8 无 BOM。
2. 顶层含 `name`（非空字符串）与 `buses`（数组）。
3. 每条总线 `kind` ∈ {`Can`, `CanFd`, `Eth`}。
4. `channel` 为 1–64 的整数。
5. 无重复 `(channel, kind == "Eth")`。
6. `Eth` 总线 `dbc` 为 `null`。
7. CAN / Can FD 总线 `dbc` 指向的文件真实存在（相对 `.clp` 目录或绝对路径）。
8. 总线名称可读且唯一。
9. `buses` 按 `channel` 升序排列。
10. （如有 `can_tp`）`can_tp` 为数组；每条配置 `channel` 为 1–64 的整数，`enabled`/`extended` 为布尔值，`groups` 为 1–3 组。
11. （如有 `can_tp`）每组 `req_id`、`resp_id` 为十进制 JSON 整数且非零，不超出 `extended` 对应范围（11 位 ≤ `0x7FF`，29 位 ≤ `0x1FFFFFFF`），且 `req_id ≠ resp_id`。
12. （如有 `can_tp`）`func_id` 如存在则为非零整数、不超范围、不等于本组请求/响应 ID，且不与同通道任何请求/响应 ID 冲突；功能寻址 ID 可被多组共用。
13. （如有 `can_tp`）同一通道内所有配置/组（含 `enabled: false`）的请求/响应 ID 互不重复。
14. （如有 `graph_configs`）为数组；内容保持原样。

## 示例

多总线 CAN / CAN FD 工程（`demo_vehicle.clp`）：

```json
{
  "name": "DemoVehicle",
  "buses": [
    { "name": "Powertrain", "channel": 1, "kind": "CanFd", "dbc": "powertrain.dbc" },
    { "name": "Body", "channel": 2, "kind": "Can", "dbc": "body.dbc" },
    { "name": "Chassis", "channel": 3, "kind": "CanFd", "dbc": "chassis.dbc" }
  ]
}
```

两条以太网总线（`demo_eth.clp`）：

```json
{
  "name": "DemoEth",
  "buses": [
    { "name": "EthApp", "channel": 3, "kind": "Eth", "dbc": null },
    { "name": "EthSensor", "channel": 5, "kind": "Eth", "dbc": null }
  ]
}
```

CAN + CAN FD + ETH 混合：

```json
{
  "name": "DemoGateway",
  "buses": [
    { "name": "Powertrain", "channel": 1, "kind": "Can", "dbc": "dbc/powertrain.dbc" },
    { "name": "Body", "channel": 2, "kind": "CanFd", "dbc": "dbc/body.dbc" },
    { "name": "EthApp", "channel": 3, "kind": "Eth", "dbc": null }
  ]
}
```

带 CAN-TP 诊断配置的工程（`cantp_example.clp`）：

```json
{
  "name": "DemoCanTp",
  "buses": [
    { "name": "Powertrain", "channel": 1, "kind": "Can", "dbc": "powertrain.dbc" }
  ],
  "can_tp": [
    {
      "enabled": true,
      "name": "诊断节点 A",
      "channel": 1,
      "extended": false,
      "groups": [
        { "req_id": 2016, "resp_id": 2024, "func_id": 2015 },
        { "req_id": 2017, "resp_id": 2025 }
      ]
    },
    {
      "enabled": true,
      "name": "扩展诊断节点 B",
      "channel": 1,
      "extended": true,
      "groups": [
        { "req_id": 416944369, "resp_id": 417001744 }
      ]
    }
  ]
}
```

其中 `2016/2024/2015` 分别是 `0x7E0/0x7E8/0x7DF`，`2017/2025` 是 `0x7E1/0x7E9`，`416944369/417001744` 是扩展帧 `0x18DA10F1/0x18DAF110`。

`spec.json` 示例（构建时原样保留 `graph_configs`，并校验 `can_tp`）：

```json
{
  "name": "DemoCanTp",
  "buses": [
    { "name": "Powertrain", "channel": 1, "kind": "Can", "dbc": "powertrain.dbc" }
  ],
  "can_tp": [
    {
      "name": "诊断节点 A",
      "channel": 1,
      "extended": false,
      "groups": [
        { "req_id": 2016, "resp_id": 2024, "func_id": 2015 }
      ]
    }
  ]
}
```

> 省略的可选字段使用默认值：`enabled` 为 `true`、`name` 为空、`channel` 为 `1`、`extended` 为 `false`。为可读性与兼容性，建议显式写出 `enabled`、`name`、`channel`、`extended`。

## 交付前自检（在 CANLog Studio 中）

1. 打开 `.clp`：工程窗口出现对应总线卡片，DBC 状态行显示已加载；如含 `can_tp`，「CAN-TP 诊断」摘要应显示 `已配置 N 条 · M 组 ID`。
2. 打开日志：状态行显示该通道帧数；若提示「日志中 CHn 无帧」，说明通道号与日志不符。
3. Trace 中出现报文名与信号摘要；Statistics 中出现报文名与速率。
4. 如含 CAN-TP：Trace 工具栏打开 `TP` 列（`CAN 默认` / `CAN FD` 预设默认包含），诊断帧应标记 `SF n` / `FF nB` / `CF sn` / `FC CTS|WAIT|OVFLW`；点击多帧帧体后底部详情的 `CAN-TP` 块应显示传输编号、状态与完整报文。

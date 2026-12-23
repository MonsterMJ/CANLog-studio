---
name: canlog-clp-builder
description: 根据 DBC 文件与通信矩阵（Excel/CSV）生成 CANLog Studio 工程配置文件 .clp（总线名称、通道号、Can/CanFd/Eth 类型、DBC 路径），并可按用户提供的 ID 生成可选 CAN-TP（ISO 15765-2）诊断配置。当用户提供 DBC、通信矩阵/信号矩阵/网络矩阵并希望生成或校对 CANLog Studio 工程配置（.clp）时使用；也用于检查已有 .clp 的通道号、类型、重复冲突以及 CAN-TP 诊断 ID 配置。Use when the user provides a DBC file and a communication matrix and wants a CANLog Studio .clp project file generated or validated, including optional CAN-TP diagnostic IDs.
---

# CANLog Studio .clp 工程配置生成

根据 **DBC + 通信矩阵** 生成 CANLog Studio 可打开的 `.clp` 工程配置文件。输出是一份 UTF-8 JSON，描述“日志里的哪个通道是什么总线、用什么 DBC 解码”；如用户提供了诊断 ID，还可附带可选的 `can_tp` 配置。格式细节见 `references/clp-format.md`。

## 核心约束（必须遵守）

1. **通道映射必须由用户确认后才能写文件**。通道号以日志实际出现的通道列为准；矩阵/日志没有给出通道号时，不要猜测，向用户要日志或映射表。
2. `.clp` 中 `kind` 大小写敏感，只能是 `Can`、`CanFd`、`Eth`。
3. `channel` 为 1–64 的整数。CAN 与 CAN FD 共用一套通道号空间，ETH 使用独立空间；同一 `(channel, kind == Eth)` 组合不能出现两次。
4. `Eth` 总线 `dbc` 必须为 `null`；CAN / Can FD 总线应有 DBC 路径。
5. DBC 路径：相对路径以 `.clp` 所在目录为基准，用 `/` 分隔；跨目录或不确定时可用绝对路径。不要把不存在的路径写进去。
6. 输出为无 BOM 的 UTF-8 JSON，`buses` 按 `channel` 升序。
7. **`can_tp` 是可选数组，没有诊断 ID 时不要臆造**。每条配置：`enabled`（bool，默认 `true`）、`name`（string，可留空，应用显示为 `CAN-TP n`）、`channel`（1–64，默认 1）、`extended`（bool，默认 `false`）、`groups`（1–3 组，至少 1 组）。每组 `req_id`、`resp_id` 为十进制整数（非 0，可带可选整数 `func_id`）；11 位标准帧 ID ≤ `0x7FF`，29 位扩展帧 ID ≤ `0x1FFFFFFF`。`req_id` 与 `resp_id` 不能相同；`func_id` 不能为 0，也不能等于本组请求/响应 ID。同一通道内，所有配置（含 `enabled=false` 的）和组的请求/响应 ID 不得重复，也不得与任何功能寻址 ID 冲突；功能寻址 ID 允许被多组共用。`can_tp` 中 ID 必须写成十进制 JSON 整数，不能写成十六进制字符串。
8. **`graph_configs` 是应用 Graphics 保存的可选数组，脚本不生成/不修改它**；如果输入的 `spec.json` 已包含该字段，必须原样保留，只校验它是数组。它不影响总线与 CAN-TP 校验。

## 工作流程

### 1. 收集输入

向用户确认以下内容（缺什么问什么，不要一次问太多）：

- **DBC 文件**路径（可多个，每个 CAN / CAN FD 总线一个）
- **通信矩阵**路径（`.xlsx` / `.xlsm` / `.csv`），及可选的 Sheet 名
- **日志文件**（`.asc` / `.blf` / `.pcap` / `.pcapng`）——用于核实通道号与帧类型；没有日志时以矩阵为准并请用户确认
- **CAN-TP 诊断 ID（可选）**：仅当用户需要 ISO 15765-2 / UDS 多帧重组时收集——所在通道、11 位标准帧还是 29 位扩展帧、请求/响应 ID（可选功能寻址 ID）、配置名称。不要从 DBC 或矩阵猜测诊断 ID。

### 2. 扫描输入

```bash
python <skill_dir>/scripts/build_clp.py inspect --dbc "<路径/dbc>" --matrix "<路径/矩阵.xlsx>"
```

输出包括：DBC 的节点/报文/信号数量；矩阵候选列（通道、总线、网络、类型、DBC 等）及其去重取值。根据扫描结果整理 **通道 ↔ 总线名 ↔ 类型 ↔ DBC** 的候选映射表。

判断要点：
- 矩阵中的“总线名称 / 网络 / Channel / 通道”列给出总线与通道；
- “CAN FD / FD / 经典 CAN / Ethernet / 以太网”等字段或日志帧类型决定 `kind`；
- 矩阵没有通道号时，可用日志核对（例如 ASC 首列 Ch 值即通道号，无 +1 偏移）。

### 3. 向用户展示映射并等待确认

用一张小表列出：通道、总线名、类型、DBC 文件（相对位置），并标出任何不确定项（如某总线找不到 DBC、矩阵与日志通道不一致）。如有 CAN-TP 配置，另附一张小表：配置名、通道、寻址（11/29 位）、请求/响应/功能 ID（同时给十六进制与十进制）。**用户确认后再生成。**

### 4. 生成 .clp

```bash
python <skill_dir>/scripts/build_clp.py build \
  --name "DemoVehicle" \
  -o "DemoVehicle.clp" \
  --bus "Powertrain|1|CanFd|powertrain.dbc" \
  --bus "Body|2|Can|body.dbc" \
  --bus "Chassis|3|CanFd|chassis.dbc"
```

- `--bus "总线名|通道号|类型|DBC路径"`，可重复；`Eth` 的 DBC 段留空或写 `null`。
- `--name` 为工程名（显示在工程窗口与标题栏）。
- 类型别名会被规范化（can→Can、canfd→CanFd、eth→Eth），但建议直接写规范值。
- DBC 若给的是绝对路径且希望改为相对路径，加 `--relativize`（成功时转为相对输出目录的 `/` 路径）。
- 可选 CAN-TP 配置用 `--cantp "名称|通道号|寻址|请求ID,响应ID[,功能ID];组2..."`：
  - 寻址写 `standard` / `11` 或 `extended` / `29`；
  - 多组用 `;` 分隔，最多 3 组；功能寻址 ID 可省略；
  - 命令行里的 ID 按**十六进制**解析（`0x` 可省），脚本会自动转换为 JSON 十进制整数。

```bash
python <skill_dir>/scripts/build_clp.py build \
  --name "DemoCanTp" -o "DemoCanTp.clp" \
  --bus "Powertrain|1|Can|powertrain.dbc" \
  --cantp "诊断节点 A|1|standard|0x7E0,0x7E8,0x7DF;0x7E1,0x7E9" \
  --cantp "扩展诊断节点 B|1|extended|0x18DA10F1,0x18DAF110"
```

- 也可以用 `--spec spec.json` 替代 `--bus`（内容为 `{"name": "DemoVehicle", "buses": [{"name": "Powertrain", "channel": 1, "kind": "CanFd", "dbc": "powertrain.dbc"}]}`）。`spec.json` 可直接包含遵循格式规范的 `can_tp`（ID 用十进制整数），脚本会校验；若包含 `graph_configs` 则原样保留。
- 从 `--spec` 追加 `--bus` / `--cantp` 时，新条目会附加到对应数组；已确认的 `can_tp` 配置也会保留。

生成时脚本会自动执行一遍校验，校验失败不会留下无效文件。

### 5. 校验与交付

```bash
python <skill_dir>/scripts/build_clp.py validate "<输出.clp>"
```

- 脚本会检查 JSON 语法、字段类型、`kind`、`channel` 范围、重复组合、DBC 文件是否存在，以及 `can_tp` 的通道/寻址范围、ID 非零、请求≠响应、同通道 ID 唯一性与功能寻址冲突；`graph_configs` 仅检查是否为数组。
- 若 CAN-TP 使用的通道在 `buses` 中未定义为 `Can` / `CanFd` 总线，脚本给出警告，请向用户确认该通道确实承载 CAN-TP 报文。
- 把校验结果和最终 `.clp` 内容展示给用户。
- 提醒用户在 CANLog Studio 中打开该 `.clp` 与日志核对：工程窗口总线卡片状态行应显示 DBC 已加载、通道有帧；CAN-TP 配置可在「工程配置 → CAN-TP 诊断 → CAN-TP 配置…」查看，Trace 的 `TP` 列应显示 `SF` / `FF` / `CF` / `FC` 标记并在详情面板重组多帧。若状态行提示「日志中 CHn 无帧」，说明通道号与日志不符，需要按日志 CH 列修正。

## 校验清单（人工复核）

- [ ] 文件名以 `.clp` 结尾，UTF-8 无 BOM
- [ ] 顶层有 `name` 与 `buses`
- [ ] 每条总线 `kind` 为 `Can` / `CanFd` / `Eth`
- [ ] `channel` 在 1–64，且不与同类型空间的通道重复
- [ ] `Eth` 总线 `dbc` 为 `null`
- [ ] DBC 相对路径以 `.clp` 所在目录为准，且文件真实存在
- [ ] 总线名在工程内唯一、可读
- [ ]（如有 `can_tp`）每条配置的 `channel` 在 1–64，`groups` 为 1–3 组，且第 1 组请求/响应 ID 完整
- [ ]（如有 `can_tp`）ID 为十进制 JSON 整数，非 0，未超出所选寻址范围（11 位 ≤ `0x7FF`，29 位 ≤ `0x1FFFFFFF`），请求 ≠ 响应
- [ ]（如有 `can_tp`）同通道所有配置/组的请求/响应 ID 互不重复，功能寻址 ID 不与其冲突（功能 ID 可多组共用）
- [ ]（如有 `graph_configs`）为数组且已原样保留，未手工改写其内容

## 资源

- `references/clp-format.md`：`.clp` 完整格式规范、通道语义、CAN-TP 字段、示例与校验清单
- `scripts/build_clp.py`：`inspect`（扫描 DBC / 矩阵）、`build`（生成）、`validate`（校验）
- `examples/`：`demo_vehicle.clp`、`demo_eth.clp`、`cantp_example.clp`、示例 DBC（`powertrain.dbc`、`body.dbc`、`chassis.dbc`）与示例矩阵 `matrix_example.csv`

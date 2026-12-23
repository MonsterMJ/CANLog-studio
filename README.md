# CANLog Studio

CANLog Studio 是一个面向 Windows 的本地离线 CAN / CAN FD / 以太网日志分析桌面工具。它围绕 `.clp` 工程配置工作：把日志中的通道与总线、DBC 数据库关联起来，提供报文 Trace（含 ISO 15765-2 CAN-TP 诊断多帧重组）、信号曲线 Graphics、Statistics 统计与 Busload 负载估算，并内置可独立运行的 DBC 编辑器 **DBC_Editor**（编辑、搜索、静态 Busload、一致性校验、DBC Diff）。

- 语言 / 框架：Rust（edition 2021）+ egui / eframe 0.38
- 平台：Windows 10 / 11 64 位，绿色免安装
- 运行方式：完全离线，所有日志与 DBC 均在本机处理，不联网、不上传数据
- 许可：MIT

---

## 目录

- [功能特性](#功能特性)
- [工作原理](#工作原理)
- [目录结构](#目录结构)
- [构建与运行](#构建与运行)
- [快速开始（示例数据）](#快速开始示例数据)
- [工程配置 .clp](#工程配置-clp)
- [使用方法](#使用方法)
- [DBC_Editor](#dbc_editor)
- [命令行参数](#命令行参数)
- [配套 AI Skill：canlog-clp-builder](#配套-ai-skillcanlog-clp-builder)
- [支持范围与限制](#支持范围与限制)
- [常见问题](#常见问题)
- [许可证与第三方声明](#许可证与第三方声明)

---

## 功能特性

| 模块 | 能力 |
| --- | --- |
| 工程配置 | `.clp`（UTF-8 JSON）定义工程名与总线列表；每条总线绑定通道号、类型（`Can` / `CanFd` / `Eth`）以及可选的 DBC（相对路径或绝对路径）；可选 `can_tp` 诊断配置与 `graph_configs` 曲线配置；在界面中修改即生效 |
| CAN-TP 诊断 | 工程内配置每条诊断链路（通道、11 / 29 位寻址、最多 3 组请求 / 响应 ID、可选功能寻址 ID、启用开关）；Trace 的 TP 列标记 `SF n` / `FF nB` / `CF sn` / `FC CTS|WAIT|OVFLW` / `CF 孤立`；详情面板显示传输编号、方向、载荷进度、流控、状态与完整重组报文 |
| 日志读取 | 支持 ASC（Vector ASCII，含 CAN / CAN FD 与绝对时间戳）、BLF（Vector Binary Logging Format，含 CAN / CAN FD / Ethernet）、CSV（CAN 域交换格式，可重新打开）、PCAP / PCAPNG / CAP（以太网，只读查看）；可一次打开或追加多个日志并按绝对时间合并；可将日志文件直接拖入 Trace / Graphics 窗口加载（多文件合并，非日志文件自动忽略并提示） |
| Trace 报文 | 时序列表与固定格式（最新值快照）两种模式；20 个可选列（含 TP 与 9 个 ETH 专用列）；列预设与自定义保存；搜索框提交制（应用 / 回车）、通道 / 类型（合并为 全部类型 / CAN / ETH / 错误帧）/ 方向即时筛选、草稿-应用式按列筛选；自动 / 手动时间窗（默认阈值 500,000 行可调）；排序；相对 / 绝对时间切换；帧跳转（窗外自动平移）；信号解码展开；可拖动 / 双击复位的详情分割条；右键复制；底部详情面板信号可拖拽到 Graphics 窗口；导出当前时间窗内筛选排序结果 CSV |
| Graphics 曲线 | 多信号曲线、独立 Y 轴、XY 模式、缩放平移、测量光标 / 差分光标（吸附最近采样点、← / → 逐点微调并越界自动平移）、采样点样式、线宽 / 字号 / 小数位设置、信号配置保存与复用、导出 CSV；添加信号支持按信号名 / 信号描述 / 报文名 / 总线搜索，可从 Trace 详情拖拽信号到指定 Graphics 窗口；同时间戳同 ID 多帧时每信号取首帧 |
| Statistics 统计 | 通道 Busload 表（`CH / 总线 / 类型 / 帧数 / 比特率 / Busload`）与按报文统计表（`CH / 总线 / ID / 报文名 / 帧数 / 速率(帧/s) / 平均长度 / 负载(%)`）；按日志帧实际长度与帧标志动态估算，位填充 ×1.1，错误帧不计 |
| DBC Busload（静态） | DBC_Editor 根据 DBC 周期属性与 DLC 估算整车 / 单报文静态 busload；支持手动填写标称 / 数据波特率；事件报文排除与提示 |
| 多桌面 / 多实例 | 最多 10 个桌面；每个桌面可接入工程配置、Statistics 以及最多各 4 个 Trace / Graphics 实例；同一实例可在多窗口镜像同步；桌面可独立为系统窗口；一键分屏布局、层叠、平铺 |
| DBC_Editor | 树形浏览、网络总览编辑、报文 / 信号 / Layout 位图、对象增删、全局搜索（Ctrl+K）、一致性校验、DBC Diff 对比、静态 Busload |
| 日志转换 | 界面「工具 → 日志转换」与命令行 `--convert`：CAN 域 ASC / BLF / CSV 互转（保留错误帧；以太网帧会跳过并计数） |
| 主题与设置 | 浅色 / 深色主题；界面偏好、列配置、曲线配置、桌面布局、自动时间窗阈值（`trace_auto_window_rows`）自动保存到程序同目录 `canlog-studio.settings.json` |
| 关于 | 顶部「关于」菜单打开关于窗口，显示软件版本、作者、MIT 许可证与 GitHub 项目地址，支持一键复制地址或在浏览器中打开 |
| 配套 AI Skill | `skills/canlog-clp-builder`：根据 DBC 与通信矩阵（Excel / CSV）辅助生成并校验 `.clp` 工程配置，支持可选 `can_tp` 诊断配置（`--cantp` / `--spec`） |

---

## 工作原理

### 总体架构

仓库是一个 Cargo workspace，按职责分为三层：

```text
src/ (canlog-studio 可执行入口)
  ├── canlog-core  (core/)      纯逻辑库：DBC 解析、日志解析、工程读写、Busload 计算、格式转换、自检
  ├── canlog-ui    (ui/)        egui 界面：工程配置、Trace、Graphics、Statistics、多桌面、设置、导出
  └── DBC_Editor   (dbc-editor/) 独立可执行的 DBC 编辑器与检查工具，依赖 canlog-core
```

- `core` 与 `ui` 为 `dylib` crate，运行时由 `canlog-studio.exe` 动态链接 `canlog_core.dll` / `canlog_ui.dll`。
- `dbc-editor` 编译为独立程序 `DBC_Editor.exe`，也可由主程序菜单「工具 → DBC Editor」或总线卡片「打开」按钮启动。
- `vendor/winit` 是经过本地补丁的 winit，通过根 `Cargo.toml` 的 `[patch.crates-io]` 引用，构建时不可缺失。

### 数据流

1. **工程加载**：读取 `.clp` 得到 `Project { name, buses, can_tp, graph_configs }`。若总线 `dbc` 为相对路径，则以 `.clp` 所在目录为基准解析；DBC 文件优先按 UTF-8 读取，失败时回退 GBK。`graph_configs` 由 Graphics 保存并原样保留。
2. **日志加载**：按扩展名识别日志格式，解析为统一的帧序列（经典 CAN / CAN FD / 以太网 / 错误帧），每条帧带有通道号、时间戳、方向、ID、数据与标志位（扩展帧 / FD / BRS）。打开多个日志时按绝对时间排序合并为一个视图。
3. **关联解码**：以「通道号 → 工程总线 → DBC」建立映射；同一通道上的 CAN 帧按 `(ID, 是否扩展帧)` 查找报文定义，按起始位、长度、字节序（Intel / Motorola）、有符号性、Factor / Offset、值表与多路复用解出物理值。CAN 与 CAN FD 共用一套通道号，ETH 使用独立的通道号空间。
4. **CAN-TP 重组**：若工程配置了 `can_tp`，对匹配 `(通道, 是否扩展帧, CAN ID)` 的 CAN 帧按 ISO 15765-2 识别 SF / FF / CF / FC 并重组多帧；功能寻址帧按请求侧处理；`7DF` 等广播请求可被多组共用。仅做传输层重组，不解析 UDS 服务。
5. **视图同步**：所有桌面、Trace / Graphics / Statistics 窗口共享同一份工程与解码结果；修改工程、重新加载 DBC 或切换日志后自动刷新。

### Busload 估算原理

Busload 计算集中在 `core/src/busload.rs`，被 Statistics（日志）与 DBC_Editor（DBC 静态估算）共用。

**单帧位数**（`STUFF_FACTOR = 1.1` 固定估算位填充开销；位填充无法从 DBC 或载荷还原）：

- 经典 CAN：
  - 标准帧：`47 + 8N` bit
  - 扩展帧：`67 + 8N` bit
- CAN FD：
  - 仲裁段头部：标准帧 `17` bit，扩展帧 `36` bit
  - 数据段：`9 + 8N + CRC` bit，其中 `N ≤ 16` 时 CRC 为 17 bit，否则为 21 bit
  - 帧尾：`13` bit（CRC delimiter、ACK、EOF、IFS）
  - 开启 BRS 时：仲裁段 `(头部 + 帧尾) × 1.1` 按标称波特率计时，数据段 `(9 + 8N + CRC) × 1.1` 按数据波特率计时；未开启 BRS 时整帧按标称波特率计时

**单帧耗时**：

```text
t = nominal_bits / nominal_bitrate + data_bits / data_bitrate
```

**静态估算（DBC_Editor）**：

```text
load_% = t × (1000 / cycle_ms) × 100
```

- 只有 `GenMsgCycleTime > 0` 才被视为周期；`GenMsgCycleTimeFast` 仅是事件触发报文的快速重发间隔。
- 仅有 `GenMsgCycleTimeFast` 而没有 `GenMsgCycleTime` 的报文不纳入周期负载计算，会在卡片中提示被排除的条数，并在明细表中给出跳过原因。
- 标称波特率来源：`BS_` 或网络属性 `Baudrate / NominalBaudrate / NominalBitrate / Bitrate`；数据波特率来源：`DataRate / DataBaudrate / DataBaudRate / DataBitrate / FDBaudrate / FDBitrate / BaudrateData / DataPhaseBitrate`。
- DBC 未声明波特率时，可在「设置波特率…」对话框手动填写（纯数字默认按 kbit/s，也支持 `500 kbit/s`、`2 Mbit/s`、`500000 bit/s` 等写法），手动值优先于 DBC 声明值；可一键恢复 DBC 声明值。
- 缺失标称波特率、周期属性或 CAN FD 数据波特率的报文会被跳过并显示原因，不会按 0 计入。

**日志估算（Statistics）**：

- 对每帧按实际长度与帧标志计算 `t`，按通道累计，再除以日志总时长（首帧到末帧）得到通道 Busload；错误帧不计入。
- 按报文统计时同样给出每个 `CH + ID` 的负载占比。
- 若缺少 CAN FD 数据波特率，数据段会按标称波特率估算并在结果旁标注 `≈`。

### 多日志合并

支持一次打开或追加多个日志；合并时按日志记录的绝对时间将帧排序，并统一映射到同一套工程与 DBC 上（同一通道号跨日志复用同一个 DBC）。

### DBC 一致性校验原理

`dbc-editor/src/validate.rs` 对当前 DBC 做结构与语义检查，结果按「错误 → 警告」排序；带报文 / 信号定位信息的条目可在界面中点击跳转。检查项包括：

| 级别 | 代码 | 检查内容 |
| --- | --- | --- |
| 错误 | `ID` | 同一总线上标准帧或扩展帧 ID 冲突 |
| 错误 | `DLC` | 报文 DLC 超过 64 字节 |
| 错误 | `SIG_LEN` | 信号长度为 0 或超过 64 位 |
| 错误 | `SIG_RANGE` | 信号占用位超出报文 DLC 范围 |
| 错误 | `OVERLAP` | 同一报文内信号位重叠（按多路复用分组判断） |
| 警告 | `BITRATE` | 未声明标称波特率，静态 Busload 无法估算 |
| 警告 | `DATA_BITRATE` | 总线上存在 CAN FD 报文但未声明数据波特率 |
| 警告 | `FD` | DLC 大于 8 字节但未标记为 CAN FD |
| 警告 | `FD_DLC` | CAN FD 报文 DLC 不是标准值（0–8、12、16、20、24、32、48、64） |
| 警告 | `NAME` / `SIG_NAME` / `NODE` | 报文重名、同一报文内信号重名、节点重名 |
| 警告 | `MSG_SYMBOL` / `SIG_SYMBOL` / `NODE_SYMBOL` | 名称字符数超过 32（对应 CANdb++ 的 Long CANdb symbol 限制） |
| 警告 | `MSG_NODE` / `SIG_RX` | 报文发送节点 / 信号接收节点未在 `BU_` 中定义（忽略 `Vector__XXX`） |
| 警告 | `CYCLE` | 发送类型为周期型（Periodic / Cyclic）但缺少有效的 `GenMsgCycleTime` |
| 警告 | `SIG_FACTOR` / `SIG_RANGE_VAL` | 信号 Factor 为 0；最小值大于最大值 |
| 警告 | `VAL_SYMBOL` | `VAL_` 值描述文本超过 32 字符 |
| 警告 | `VAL_RANGE` | `VAL_` 原始值超出信号按位宽与符号性计算的范围 |
| 警告 | `VAL_DUP` | 同一信号的 `VAL_` 表中存在重复原始值 |

---

## 目录结构

```text
canlog-studio/
├── Cargo.toml                 # workspace 与主程序入口包；[patch.crates-io] winit
├── Cargo.lock
├── LICENSE                    # MIT
├── THIRD_PARTY_NOTICES.txt    # 第三方组件清单与许可原文
├── src/
│   └── main.rs                # CLI 入口：--selftest / --convert / 启动 GUI
├── core/                      # canlog-core
│   └── src/
│       ├── lib.rs             # 自检与模块导出
│       ├── project.rs         # .clp 工程模型、读写与 DBC 路径解析
│       ├── busload.rs         # 帧位数、静态 / 日志 Busload、波特率解析
│       ├── dbc/mod.rs         # DBC 解析与信号解码
│       └── log/
│           ├── mod.rs         # 帧模型、多日志合并、自检
│           ├── asc.rs / blf.rs / csv.rs / pcap.rs
│           └── convert.rs     # ASC / BLF / CSV 转换
├── ui/                        # canlog-ui
│   └── src/
│       ├── lib.rs
│       └── app.rs             # 主界面、Trace、Graphics、Statistics、多桌面、设置
├── dbc-editor/                # DBC_Editor.exe
│   └── src/
│       ├── main.rs            # 启动参数解析
│       ├── app.rs             # 编辑器界面、静态 Busload、校验窗口
│       ├── validate.rs        # 一致性校验
│       ├── diff.rs            # DBC 结构对比
│       └── search.rs          # 全局搜索
├── demo/                      # 合成示例工程与多格式示例日志（可公开分发）
├── skills/
│   └── canlog-clp-builder/    # 配套 AI Skill（SKILL.md、规范、脚本、示例）
├── vendor/
│   └── winit/                 # 本地补丁版 winit
└── docs/
    └── manual-src/            # 用户手册生成脚本与界面截图资源
```

---

## 构建与运行

### 环境要求

- Windows 10 / 11 x64
- Rust stable 工具链（edition 2021）。仓库使用 GNU 工具链验证：`x86_64-pc-windows-gnu`
- 完整源码（包含 `vendor/winit`）

### 构建

在仓库根目录执行：

```bash
RUSTFLAGS="-C prefer-dynamic" cargo build --release --workspace
```

说明：

- `core` / `ui` 为 `dylib`，需要 `-C prefer-dynamic` 才能以动态库方式正确链接并在运行时加载 `canlog_core.dll` / `canlog_ui.dll`。
- 在 Windows GNU 工具链下，请确保工具链的 `self-contained` 目录位于 `PATH` 中，以便链接器找到运行库。
- 构建产物位于 `target/release/`：
  - `canlog-studio.exe`
  - `canlog_core.dll`
  - `canlog_ui.dll`
  - `DBC_Editor.exe`

### 部署目录

将所有产物与 GNU 运行库 DLL 放在同一目录：

```text
canlog-studio.exe
canlog_core.dll
canlog_ui.dll
DBC_Editor.exe
std-<hash>.dll              # Rust GNU 工具链运行库
libgcc_s_seh-1.dll
libwinpthread-1.dll
```

程序不写注册表，仅在 exe 同目录维护 `canlog-studio.settings.json`；拷走整个目录即可迁移到其他电脑。首次运行时会自动创建默认设置文件。

### 测试与自检

```bash
# core 单元测试
cargo test -p canlog-core --lib

# DBC_Editor 单元测试（含一致性校验用例）
cargo test -p dbc-editor --bin DBC_Editor

# core 内置自检（解析 / 解码 / 转换等）
canlog-studio.exe --selftest
```

---

## 快速开始（示例数据）

`demo/` 目录提供完全合成的示例数据，不包含任何真实项目或厂商标识：

| 文件 | 内容 |
| --- | --- |
| `demo_vehicle.clp` | 工程 `DemoVehicle`：`Powertrain`（CH1，CanFd，`powertrain.dbc`）、`Body`（CH2，Can，`body.dbc`）、`Chassis`（CH3，CanFd，`chassis.dbc`） |
| `demo_vehicle.asc` / `.blf` / `.csv` | 同一组合成 CAN 日志的三种格式（132 帧，约 2 秒，含 1 条错误帧） |
| `demo_eth.clp`、`demo_eth.pcapng` | 以太网示例：`EthApp`（CH3）与 `EthSensor`（CH5），2 条以太网帧 |
| `demo_cantp.clp`、`demo_cantp.asc` | CAN-TP 诊断示例：`Diagnostic`（CH4，Can，不绑定 DBC），`can_tp` 含标准帧节点 A（请求 `7E0` / 响应 `7E8` / 功能 `7DF`，第二组 `7E1` / `7E9`）与扩展帧节点 B（`18DA10F1` / `18DAF110`）；16 帧，含单帧、多帧收发、功能寻址单帧与 1 帧孤立 CF |
| `powertrain.dbc`、`body.dbc`、`chassis.dbc` | 合成 DBC（报文、信号、周期、值表等） |

启动程序（在可执行文件所在目录执行，或传入完整路径）：

```bash
canlog-studio.exe demo\demo_vehicle.clp demo\demo_vehicle.asc
canlog-studio.exe demo\demo_eth.clp demo\demo_eth.pcapng
canlog-studio.exe demo\demo_cantp.clp demo\demo_cantp.asc
```

也可以直接双击 `canlog-studio.exe`，在界面中点击「打开工程」「打开日志」选择上述文件，或把日志文件从资源管理器直接拖到 Trace / Graphics 窗口内松开加载。打开 `demo_vehicle` 后：

1. 工程配置窗口显示三张总线卡片与 DBC 加载状态（报文数 / 信号数）。
2. Trace 窗口可看到报文名与解码信号；在时序模式下展开行可查看信号原始值 / 物理值 / 值表含义。
3. Graphics 窗口点击「+ 添加」选择信号（如 `VehSpeed`、`AccelPedal`、`BrakePedal`）绘制曲线，也可以把 Trace 详情面板中的信号名直接拖到 Graphics 窗口。
4. Statistics 窗口查看各通道的 Busload、按报文统计及负载占比。
5. 总线卡片点击「打开」进入 DBC_Editor，或单独运行 `DBC_Editor.exe demo\powertrain.dbc` 查看网络总览、静态 Busload 与一致性校验。
6. 打开 `demo_cantp` 后 Trace 默认显示 TP 列（`SF 3` / `FF 16B` / `FC CTS` / `CF 1` / `CF 孤立` 等），选中首帧 / 连续帧可在底部详情查看完整重组报文与流控信息。

日志转换命令行示例：

```bash
canlog-studio.exe --convert demo\demo_vehicle.asc demo\out.blf --format=blf
canlog-studio.exe --convert demo\demo_vehicle.asc demo\out.csv --format=csv
```

---

## 工程配置 .clp

`.clp` 是 UTF-8 编码的 JSON 文件：

```json
{
  "name": "DemoVehicle",
  "buses": [
    { "name": "Powertrain", "channel": 1, "kind": "CanFd", "dbc": "powertrain.dbc" },
    { "name": "Body",       "channel": 2, "kind": "Can",   "dbc": "body.dbc" },
    { "name": "Chassis",    "channel": 3, "kind": "CanFd", "dbc": "chassis.dbc" }
  ]
}
```

### 字段说明

| 字段 | 说明 |
| --- | --- |
| `name` | 工程名称，显示在工程窗口与标题栏 |
| `buses` | 总线数组 |
| `buses[].name` | 总线名称，建议全工程唯一，便于在 Trace / Statistics 中识别 |
| `buses[].channel` | 通道号，整数 1–64 |
| `buses[].kind` | 总线类型：`Can`、`CanFd`、`Eth`（大小写敏感） |
| `buses[].dbc` | `null` 或 DBC 路径。相对路径以 `.clp` 所在目录为基准（建议使用 `/` 分隔），也可写绝对路径；`Eth` 总线应为 `null` |
| `can_tp`（可选） | CAN-TP（ISO 15765-2）诊断配置数组；为空或省略时不写入文件。每项：`enabled`（bool，默认 `true`）、`name`（string，可空，界面显示 `CAN-TP n`）、`channel`（1–64，默认 1）、`extended`（bool，默认 `false`=11 位标准帧，`true`=29 位扩展帧）、`groups`（1–3 组，第 1 组必填） |
| `can_tp[].groups[]` | `req_id`、`resp_id`：十进制 JSON 整数，非 0 且不能相等；`func_id`（可选）：功能寻址 ID，非 0，不能等于本组请求 / 响应 ID |
| `graph_configs`（可选） | 应用 Graphics 保存的曲线配置数组；脚本与手工编辑时原样保留，不手工改写内容 |

### 通道与路径规则

- **通道号必须与日志一致**：日志中 CH1 的数据只有绑定到工程里的 CH1 才能解码；若总线卡片提示「日志中 CHn 无帧」，说明通道号与日志不一致。
- **CAN / CAN FD 共用一套通道号空间**，因此 `Can` 与 `CanFd` 总线不能使用同一通道；**ETH 使用独立的通道号空间**，可与 CAN 使用相同数字而不冲突，但两个 ETH 总线不能占用同一通道。
- 重名校验建议总线名唯一；最短可用配置只需 `name` 与 `buses`。
- 在界面中新建工程、添加总线并修改字段后保存即可自动写出合法 `.clp`；总线按通道号排序保存。
- DBC 路径建议使用相对路径，保证整个工程目录可整体拷贝和迁移。
- **CAN-TP 规则**：`.clp` 中 ID 使用十进制 JSON 整数（`0x7E0` → `2016`、`0x18DA10F1` → `416944369`），界面输入框按十六进制解析（`0x` 可省）。11 位标准帧 ID ≤ `0x7FF`；29 位扩展帧 ID ≤ `0x1FFFFFFF`。同一通道内所有配置 / 组（含 `enabled: false`）的请求 / 响应 ID 不得重复；功能寻址 ID 不得与任何请求 / 响应 ID 冲突，但可被多组共用；禁用的配置仍须通过校验。诊断通道不强制出现在 `buses` 中。

带 CAN-TP 的示例（`demo_cantp.clp`）：

```json
{
  "name": "DemoCanTp",
  "buses": [
    { "name": "Diagnostic", "channel": 4, "kind": "Can", "dbc": null }
  ],
  "can_tp": [
    {
      "enabled": true,
      "name": "诊断节点 A",
      "channel": 4,
      "extended": false,
      "groups": [
        { "req_id": 2016, "resp_id": 2024, "func_id": 2015 },
        { "req_id": 2017, "resp_id": 2025 }
      ]
    },
    {
      "enabled": true,
      "name": "扩展诊断节点 B",
      "channel": 4,
      "extended": true,
      "groups": [
        { "req_id": 416944369, "resp_id": 417001744 }
      ]
    }
  ]
}
```

---

## 使用方法

### 打开工程与日志

- 通过菜单 / 「打开工程」选择 `.clp`（或兼容的 `.json`）；通过「打开日志」选择一个或多个日志文件，或在已有日志上追加日志。
- 也可以把 `.clp`、日志路径作为命令行位置参数同时传入。
- **拖入加载**：把日志文件从资源管理器直接拖到 Trace 或 Graphics 窗口内，目标窗口会高亮并提示「松开以加载日志」，松开即加载；一次拖入多个日志按多日志合并规则加载，混入的非日志文件会被忽略并在状态栏提示。拖到其他窗口或窗口外、或全部为不支持的文件（仅支持 `.asc` / `.blf` / `.csv` / `.pcap` / `.pcapng` / `.cap`）时，状态栏给出提示且不加载任何内容。
- 打开日志后底部状态栏显示帧数统计（CAN / ETH / 错误帧）；未绑定 DBC 或 DBC 加载失败的通道会给出提示。
- 在外部工具或 DBC_Editor 修改并保存 DBC 后，回到工程配置窗口点击 **重新加载全部 DBC**，无需重新打开日志。

### Trace 报文

- **时序 / 固定格式**：时序模式按时间顺序显示全部帧，行首 `+` 可展开信号解码表；固定格式模式对每个 `CH + ID` 只保留最新一帧，适合观察最新值。
- **工具栏**：两行工具栏（窄窗口自动换行），提供时序 / 固定格式、搜索框 + 应用、通道 / 类型 / 方向下拉、清除筛选、时间窗、列配置、字段 ▾、帧计数、排序指示 / 取消排序、时间格式、跳转秒 / 跳转 / 首帧 / 末帧、导出 CSV。
- **列与预设**：共 20 个可选列（11 个通用列含 TP + 9 个 ETH 专用列）。内置 `CAN 默认`（含 TP）、`CAN FD`（CAN 默认 + 信号摘要）、`ETH` 三套预设；`字段 ▾` 可逐列开关并带「显示全部 / 恢复默认」；可保存 / 删除自定义预设。
- **类型下拉**：合并为 `全部类型 / CAN（含 CAN FD 与 CAN FD BRS）/ ETH / 错误帧` 四项；通道、类型、方向下拉即时生效。
- **搜索与筛选**：搜索框输入 ID / 报文名 / 数据 / 信号名后点击「应用」或按回车提交。每个列标题的漏斗按钮打开筛选面板：文本输入与候选值勾选先作为草稿预览，点击「应用」或按 Enter 才提交；「清除该列筛选」立即清空本列并保持弹窗打开；「关闭」/ Esc / 点击外部丢弃草稿。多个条件为「与」关系，「清除筛选」一次清空（并在存在筛选时解除时间窗锁定）。
- **时间窗**：工具栏「时间窗」打开弹窗，可设置手动起止秒或调整自动窗口阈值（默认 500,000 行，范围 1–500,000,000，全局保存）。打开日志、应用筛选或清空筛选后若候选行数超过阈值，自动限定时间窗并在工具栏下方显示提示条（`已自动限定时间窗` / `自动时间窗` / `时间窗` + 时间范围、窗口内 / 匹配 / 全部帧数 + 阈值），可点「显示全部」（进入锁定，暂停自动窗口）或「调整…」；锁定后提示条变为 `已显示全部`，可点「恢复自动窗口」。时间窗仅当前日志会话临时生效，不写入工程；切换日志重置。
- **时间与跳转**：支持相对时间与绝对时间；输入秒数跳转到最接近的帧，或一键首帧 / 末帧；目标在时间窗外时自动平移窗口并锁定。
- **详情、分割条与复制**：选中行在底部显示完整帧信息、信号表与 CAN-TP 重建块（如有）。列表与详情之间的分割条可上下拖动调整高度，双击恢复默认高度，悬停提示操作方式；详情面板可滚动。右键可复制十六进制数据或 ID。若选中的行因筛选或时间窗不再可见，选择会被清空。
- **CAN-TP 重建**：配置了 `can_tp` 后，TP 列标记 `SF n` / `FF nB` / `CF sn` / `FC CTS|WAIT|OVFLW` / `CF 孤立` / `无效`；功能寻址按请求侧处理并标记「功能请求」。详情 CAN-TP 块显示 `配置名 · TP 标记`、通道 / 寻址 / 第 k 组请求响应功能 ID、`传输 #N`、方向、载荷帧进度、流控列表、状态（完成 / 未完成 / 异常）与完整报文 hex；孤立 CF 给出提示。诊断通道无需绑定 DBC；若绑定含诊断 ID 的 DBC，信号解码照常显示。
- **拖拽信号到 Graphics**：在底部详情面板的信号表中按住信号名（如 `MotorSpeed`）拖到任意 Graphics 窗口内，松开即把该信号添加到该窗口并绘制曲线；拖动时鼠标旁显示「+ 信号名」，目标窗口高亮并提示「松开以添加信号」，不会选中或复制文字。
- **导出 CSV**：导出当前时间窗内、当前筛选与排序后的全部行，列顺序与当前显示列一致。

### Graphics 曲线

- 点击「+ 添加」按信号名 / 信号描述（注释）/ 报文名 / 总线搜索并添加信号（信号目录来自已成功加载 DBC 的 CAN / CAN FD 总线）。
- 也可以从 Trace 底部详情面板把信号名直接拖到任意 Graphics 窗口（Graphics 1–4 均可）添加曲线；若信号已在该窗口中，状态栏会提示已在其中。
- 滚轮缩放 X 轴、Ctrl+滚轮或在左侧 Y 轴滚轮缩放 Y 轴、拖左侧 Y 轴平移、拖图面平移 X、双击适应全部。
- 工具栏支持独立 Y 轴、测量光标、差分光标（Δt / Δv）、XY 模式（选择某个信号作为 X 轴）、显示设置；信号列表可设置采样点样式和单信号线宽。
- 测量 / 差分光标在悬停、点击放置与拖动时自动吸附最近的可见采样点；点击或拖动确定活动光标后，绘图区获得焦点或被鼠标悬停（且未在文本输入框）时可用 `←` / `→` 逐点移动活动光标，目标超出视图范围时按当前跨度自动平移（保留 5% 边缘留白）；数据或信号变化后重新吸附。
- 同一时间戳、同一 CAN ID 出现多帧时，每个信号只取首帧参与曲线绘制、读数与 CSV 导出。
- 可保存 / 切换 / 删除自定义信号配置；导出 CSV 支持全部时间或当前视图范围，时间模式首列为 `time_s`，列名为 `报文名::信号名`。

### Statistics 统计

- 概览显示日志时长、总帧数、CAN / ETH / 错误帧数与标识符种类数。
- **通道 Busload** 表：`CH / 总线 / 类型 / 帧数 / 比特率 / Busload`，按日志实际帧长度与帧标志估算，位填充按 ×1.1，错误帧不计入；比特率来自通道所绑定 DBC 的声明（`BS_` 或 `Baudrate` 等，CAN FD 同时显示数据波特率），未声明时显示 `—`；缺少 CAN FD 数据波特率时数据段按标称波特率估算并在 Busload 后标注 `≈`。未配置的 CAN 通道以 `CHn` / `CAN（未配置）` 列出。
- **按报文统计** 表：`CH / 总线 / ID / 报文名 / 帧数 / 速率(帧/s) / 平均长度 / 负载(%)`；标准帧与扩展帧分别统计；以太网按通道汇总为 `ETH` 行（负载显示 `—`）；错误帧不进入逐标识符行，也不计入 Busload；按 CH 升序、同通道帧数降序排序。
- 日志加载或工程 / DBC 修改后统计自动刷新。

### 多桌面与独立窗口

- 最多 10 个桌面；右键桌面标签可重命名、关闭桌面（至少保留 1 个）、在独立系统窗口打开或合回主窗口。
- 每个桌面可接入工程配置、Statistics 与最多各 4 个 Trace / Graphics 实例（Trace 1–4、Graphics 1–4），通过 `Trace ▾` / `Graphics ▾` 下拉菜单管理；未被任何桌面使用的实例可移除。
- 同一个实例被多个前台窗口接入时视图状态镜像同步；不同实例状态独立。
- 「布局」菜单提供左右分屏、上下分屏、左主右辅、上主下辅、四宫格、单窗铺满六种一键布局；另有层叠、平铺与重置布局。

### 主题与设置文件

- 菜单「主题」切换深色 / 浅色，立即生效并作用于主窗口、子窗口与独立窗口。
- 界面偏好、Trace 列配置、Graphics 配置、桌面布局、主题与自动时间窗阈值（`trace_auto_window_rows`）保存在 exe 同目录的 `canlog-studio.settings.json`；不包含工程与日志数据。
- Trace 的时间窗范围、锁定状态、详情面板高度以及各实例的筛选、光标等视图状态仅本次运行有效，不写入设置文件。
- 如需恢复出厂设置，关闭程序后删除该设置文件即可。

### 日志格式与转换

| 格式 | 读取 | 写出 / 转换 | 说明 |
| --- | --- | --- | --- |
| ASC | 支持 | 支持 | Vector ASCII，含 CAN / CAN FD，支持绝对时间戳 |
| BLF | 支持 | 支持 | Vector Binary Logging Format，含 CAN / CAN FD / Ethernet |
| CSV | 支持 | 支持 | CAN 域交换格式，可重新打开；不含以太网帧 |
| PCAP / PCAPNG / CAP | 支持 | 不支持 | 以太网抓包只读查看，不参与转换 |

- 界面入口：**工具 → 日志转换**；命令行入口：`--convert <输入> <输出> [--format=asc|blf|csv]`。
- 转换保留错误帧；若输入包含以太网帧，会跳过并计数；不支持 CAN 转 PCAP。

---

## DBC_Editor

### 启动方式

- 主程序菜单「工具 → DBC Editor」；
- 工程配置窗口总线卡片的「打开」按钮（打开该总线已绑定的 DBC）；
- 直接运行 `DBC_Editor.exe` 后 Ctrl+O 打开；
- 命令行 `DBC_Editor.exe <file.dbc> [--theme=dark|light] [--validate] [--diff=<other.dbc>]`。

主程序会在同目录及上级目录查找 `DBC_Editor.exe`（兼容旧名 `rustdb-editor.exe`）；DBC_Editor 为独立进程，保存后需在主程序点击「重新加载全部 DBC」。

### 主要功能

- **树形浏览**：`Network` 下分组显示节点、报文、未归类报文、属性定义、值表；报文行显示 `0xID · xB · n`。
- **网络总览**：全网络信号汇总表，支持原地编辑关键属性（起始位、长度、字节序、值类型、Factor / Offset、Min / Max、单位、值表、注释等）。
- **报文 / 信号 / Layout 位图**：编辑报文 ID、名称、DLC、发送者、扩展帧、CAN FD、注释与报文属性；信号表格与详情页；位图直观展示各信号位占用与重叠。
- **对象增删**：新增 / 删除报文、节点、信号、属性定义、值表。
- **全局搜索（Ctrl+K / Ctrl+P）**：前缀 `m:` 报文、`s:` 信号、`n:` 节点、`a:` 属性定义；支持模糊匹配；↑ / ↓ 选择，Enter 跳转，Esc 关闭。
- **编码处理**：读取 UTF-8，失败自动回退 GBK；保存统一写出 UTF-8。
- **静态 Busload**：在 `Network` 网络总览中显示静态 Busload 卡片（总负载、计入 / 跳过数量、逐报文明细与跳过原因）；仅 `GenMsgCycleTime > 0` 的报文视为周期，仅有 `GenMsgCycleTimeFast` 的事件报文不纳入计算并给出排除提示；波特率优先取 DBC 声明（`BS_` / `Baudrate` / `DataRate` 等），未声明时可在卡片中「设置波特率…」手动填写（纯数字默认 kbit/s，也支持 `500 kbit/s`、`2 Mbit/s` 等），手动值优先并支持一键恢复 DBC 值；缺失波特率或周期属性的报文跳过并显示原因。
- **一致性校验**：检查 ID 冲突、DLC / 信号长度与越界、位重叠、重名等错误，以及未声明标称波特率（`BITRATE`）、CAN FD 缺数据波特率（`DATA_BITRATE`）、`GenMsgCycleTime` 缺失等警告。
- **DBC Diff 对比**：A 侧为当前编辑器中的 DBC（含未保存修改），B 侧为磁盘上的另一个 `.dbc`；按报文 / 信号 / 节点 / 属性 / 值表分组列出 `+ 新增 / − 删除 / ~ 修改`。
- **与主程序联动**：修改 → 校验 → 保存 → 主程序「重新加载全部 DBC」→ Trace / Graphics / Statistics 即时更新。

### 快捷键

| 快捷键 | 功能 |
| --- | --- |
| Ctrl+N / Ctrl+O | 新建 DBC / 打开 DBC |
| Ctrl+S / Ctrl+Shift+S | 保存 / 另存为 |
| Ctrl+K 或 Ctrl+P | 打开全局搜索 |
| ↑ / ↓，Enter，Esc | 在搜索结果中选择、跳转、关闭 |

---

## 命令行参数

### canlog-studio.exe

| 参数 | 说明 |
| --- | --- |
| `<file.clp> …` | 位置参数：`.clp`（或兼容的 `.json`）作为工程打开，其他文件作为日志打开；可同时提供多个 |
| `--theme=light\|dark` | 启动主题 |
| `--desktop=N` | 启动时激活第 N 个桌面（从 0 开始） |
| `--tab=project\|trace\|graphics\|stats\|all` | 指定启动时打开并聚焦的子窗口，`all` 为四个全开 |
| `--convert <input> <output> [--format=asc\|blf\|csv]` | 日志转换；未指定格式时按输出扩展名推断 |
| `--selftest` | 运行 core 自检后退出 |

### DBC_Editor.exe

| 参数 | 说明 |
| --- | --- |
| `<file.dbc>` | 启动时打开该 DBC 文件 |
| `--theme=light\|dark` | 启动主题（默认浅色） |
| `--validate` | 启动后自动执行一致性校验并显示结果 |
| `--diff=<other.dbc>` | 以当前文件为 A、`other.dbc` 为 B 打开 Diff 对比 |
| `--open-diff` | 启动后打开 Diff 对比的文件选择窗口 |

---

## 配套 AI Skill：canlog-clp-builder

当手头只有 DBC 与通信矩阵（Excel / CSV）时，可使用 `skills/canlog-clp-builder` 让 AI 辅助生成 `.clp`：

- `SKILL.md`：Skill 说明与触发条件（支持可选 CAN-TP 诊断 ID）；
- `references/clp-format.md`：`.clp` 格式规范（总线、`can_tp`、`graph_configs`）、通道与 CAN-TP 规则、校验清单；
- `scripts/build_clp.py`：`inspect` 扫描 DBC（`BO_` / `BU_`）与矩阵、`build` 生成（`--bus` / `--cantp` / `--spec`）、`validate` 校验（含 `can_tp`）；
- `examples/`：示例工程（`demo_vehicle.clp`、`demo_eth.clp`、`cantp_example.clp`）、示例 DBC 与示例矩阵。

使用流程：

1. 将整个 `canlog-clp-builder` 目录复制到所用 AI 工具的 Skill 目录，使其被识别。
2. 向 AI 提供 DBC 路径、通信矩阵路径以及日志格式（ASC / BLF / PCAP）。如需 CAN-TP 重组，同时提供诊断通道、11 / 29 位寻址及请求 / 响应 ID（可选功能寻址 ID）；AI 不会从 DBC 或矩阵猜测诊断 ID。
3. AI 运行脚本列出「通道号 ↔ 总线名称 ↔ 总线类型 ↔ DBC」的建议映射；如有 CAN-TP，另列出配置名、通道、寻址与 ID（十六进制 + 十进制）。
4. **通道映射与 CAN-TP 配置必须由用户确认**：以日志中实际出现的通道号为唯一依据，AI 不自行猜测。
5. 确认后生成并校验 `.clp`（`can_tp` ID 在 JSON 中为十进制整数；命令行 `--cantp "名称|通道|standard|0x7E0,0x7E8,0x7DF;0x7E1,0x7E9"` 使用十六进制，`--spec` 原样保留 `graph_configs`），再在 CANLog Studio 中打开核验各总线卡片状态、通道是否有帧以及 TP 列标记 / 详情重组。

---

## 支持范围与限制

**支持**

- 工程配置 `.clp`；CAN / CAN FD / ETH 三类总线；可选 `can_tp` 诊断配置；`graph_configs` 曲线配置保留；
- 日志：ASC、BLF、CSV、PCAP / PCAPNG / CAP；
- DBC 解码：报文名、信号物理值、单位、值表、多路复用、注释；
- CAN-TP（ISO 15765-2）传输层重组：SF / FF / CF / FC、功能寻址、11 / 29 位寻址、每配置最多 3 组 ID；TP 列与详情完整报文展示；
- Trace、Graphics（光标采样点吸附与 ← / → 逐点微调）、Statistics、Busload（日志动态估算 + DBC 静态估算）；
- 日志文件拖入 Trace / Graphics 窗口加载、Trace 详情信号拖拽到 Graphics 窗口添加曲线；
- 多桌面（最多 10 个）、多 Trace / Graphics 实例（各最多 4 个）、独立窗口与一键布局；
- CAN 域 ASC / BLF / CSV 互转；
- DBC_Editor 的编辑、搜索、一致性校验、Diff 与静态 Busload。

**暂不支持 / 注意事项**

- 不支持实时采集、在线仿真、报文发送或 UDS 诊断，仅分析已保存的日志文件；CAN-TP 仅做 ISO 15765-2 多帧重组并展示原始报文，不解析 UDS 服务或 DID 含义。
- 不提供 CAPL 解释执行、脚本引擎或面板设计器。
- 不支持 ARXML、LDF、Fibex 等数据库格式，也不支持 MAT、MDF4、SIG 等日志格式。
- PCAP / PCAPNG / CAP 仅只读查看，不参与转换；不支持 CAN → PCAP。
- CSV 交换格式只包含 CAN 域帧，不含以太网帧。
- 多日志合并时，同一通道号跨所有日志复用同一个 DBC，不支持按日志源区分不同 DBC。
- 以太网总线不需要也不能绑定 DBC，以太网帧不产生 Graphics 信号。
- Trace「固定格式」模式只保留每个 `CH + ID` 的最新一帧，帧数显示少于原始日志属于设计行为。
- Trace 的时间窗、锁定状态与详情面板高度仅当前会话有效；自动时间窗阈值为全局设置。Busload 为估算值：位填充固定 ×1.1，不还原真实填充位。
- 日志在打开时整份载入内存，超大文件（数百 MB 以上）的加载时间和内存占用会显著增加。
- 完全离线运行，不联网、不收集数据、不自动更新。
- 拖放仅支持把日志文件拖入 Trace / Graphics 窗口加载，不支持通过拖放打开 `.clp` 工程、DBC 或其他文件类型。

---

## 常见问题

**双击 exe 提示缺少 DLL？**
确保 `canlog-studio.exe`、`canlog_core.dll`、`canlog_ui.dll`、`DBC_Editor.exe` 与 GNU 运行库 DLL 在同一目录，不要单独拷走 exe。

**Trace 只显示 ID 和数据，没有报文名和信号？**
对应通道未成功绑定 DBC。检查工程配置窗口总线卡片状态，确认 DBC 路径（相对 `.clp` 目录）正确，必要时点击「重新加载全部 DBC」。

**提示「日志中 CHn 无帧」？**
工程中该总线的通道号与日志实际通道号不一致，查看日志 CH 列后修正通道号。

**拷到另一台电脑后 DBC 读取失败？**
把 `.clp` 中的 DBC 路径改为相对于 `.clp` 的路径，并保持 DBC 相对位置不变。

**在 DBC_Editor 保存后主程序没变化？**
主程序不会自动监视 DBC 文件，请在工程配置窗口点击「重新加载全部 DBC」。

**DBC 中的中文注释乱码？**
编辑器读取 UTF-8 失败会自动回退 GBK；保存时统一写为 UTF-8，建议确认原文件编码并保留原始备份。

**界面布局乱了如何恢复？**
布局 → 重置默认布局；彻底重置可关闭程序后删除 `canlog-studio.settings.json`。

**打开大日志后 Trace 只显示一部分，顶部出现「已自动限定时间窗」？**
候选行数超过自动时间窗阈值（默认 500,000 行），Trace 自动限定时间范围以避免一次性渲染全部行。点击提示条「显示全部」可查看全部帧（进入锁定状态，筛选不再触发自动窗口）；点击「时间窗」→ 修改「阈值」并「应用自动窗口」可调整全局阈值；锁定后点「恢复自动窗口」回到自动模式；切换日志会重置时间窗。

**TP 列全是 `—`，看不到 CAN-TP 标记？**
确认工程已配置 `can_tp`（工程配置 →「CAN-TP 配置…」），且通道号、11 / 29 位寻址、请求 / 响应 ID 与日志帧一致、配置处于启用状态，并确认 TP 列已显示（`CAN 默认` / `CAN FD` 预设默认包含，或在「字段 ▾」中勾选）。关闭或禁用的配置不参与标记。

**在搜索框输入关键字后列表没有过滤？**
搜索框需点击「应用」或按回车提交；通道 / 类型 / 方向下拉为即时生效。按列筛选同样采用草稿制，输入或勾选后需点击「应用」/ Enter，关闭弹窗会丢弃未应用的草稿。

**Graphics 光标如何逐点微调？**
光标会自动吸附最近采样点；点击或拖动选中活动光标后，在绘图区悬停或取得焦点（且未在文本框输入）时按 `←` / `→` 移到上一个 / 下一个采样点，超出视图会自动平移。

**Statistics 的 Busload 为何显示 `—` 或带 `≈`？**
`—` 表示该通道绑定的 DBC 未声明标称波特率（`BS_` 或 `Baudrate` 等）；`≈` 表示 CAN FD 未声明数据波特率，数据段按标称波特率估算。可在 DBC 中补充波特率，或在 DBC_Editor 的静态 Busload 卡片中手动设置波特率。

**DBC_Editor 静态 Busload 中某些报文被跳过？**
静态 Busload 只统计 `GenMsgCycleTime > 0` 的周期报文；仅有 `GenMsgCycleTimeFast` 的事件报文不纳入并给出排除提示；缺少周期属性或波特率的报文会跳过并显示原因，可在卡片中手动「设置波特率…」。

---

## 许可证与第三方声明

本项目采用 [MIT License](LICENSE) 发布，版权人：`Monster_MeiJiang`。

GitHub 项目地址：https://github.com/MonsterMJ/CANLog-studio.git

程序依赖的第三方 Rust crate 及其许可声明汇总在 [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) 中，包含组件清单与去重后的许可原文；随仓库附带的 `vendor/winit` 保留其原始许可文件（Apache-2.0）。分发或再发布时请保留 `LICENSE` 与 `THIRD_PARTY_NOTICES.txt`。

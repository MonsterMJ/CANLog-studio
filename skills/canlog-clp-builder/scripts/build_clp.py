#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""CANLog Studio .clp helper: inspect DBC / matrix, build and validate .clp files."""
import argparse
import csv
import json
import os
import re
import sys

try:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
except Exception:
    pass

VALID_KINDS = ("Can", "CanFd", "Eth")
KIND_ALIASES = {
    "can": "Can", "classiccan": "Can", "classic_can": "Can", "经典can": "Can",
    "canfd": "CanFd", "can_fd": "CanFd", "can-fd": "CanFd", "fd": "CanFd",
    "eth": "Eth", "ethernet": "Eth", "以太网": "Eth",
}
EXT_ALIASES = {"extended", "ext", "29", "29位", "29位扩展", "扩展", "扩展帧"}
STD_ALIASES = {"standard", "std", "11", "11位", "11位标准", "标准", "标准帧"}
MAX_CANTP_GROUPS = 3  # 应用内每条 CAN-TP 配置最多 3 组 ID


def is_int(v):
    return isinstance(v, int) and not isinstance(v, bool)


def read_text(path):
    with open(path, "rb") as f:
        data = f.read()
    for enc in ("utf-8-sig", "utf-8", "gb18030"):
        try:
            return data.decode(enc)
        except UnicodeDecodeError:
            continue
    return data.decode("utf-8", errors="replace")


# ---------------------------------------------------------------- inspect DBC
def inspect_dbc(path):
    text = read_text(path)
    nodes = []
    m = re.search(r"^BU_\s*:\s*(.*)$", text, re.M)
    if m:
        nodes = [n for n in m.group(1).replace(";", " ").split() if n]
    msgs = []
    cur = None
    for line in text.splitlines():
        bm = re.match(r"\s*BO_\s+(\d+)\s+(\w+)\s*:\s*(\d+)\s+(\w+)", line)
        if bm:
            cur = {"id": int(bm.group(1)) & 0x1FFFFFFF, "name": bm.group(2),
                   "dlc": int(bm.group(3)), "sender": bm.group(4), "signals": 0,
                   "fd": bool(int(bm.group(1)) & 0x80000000)}
            msgs.append(cur)
            continue
        if cur is not None and re.match(r"\s+SG_\s+\w+", line):
            cur["signals"] += 1
        elif re.match(r"\S", line) and not line.startswith(" "):
            if not line.lstrip().startswith(("SG_", "CM_", "BA_", "VAL_")):
                cur = None
    return {"file": os.path.abspath(path), "nodes": nodes, "messages": msgs}


def print_dbc(info):
    msgs = info["messages"]
    total_sig = sum(m["signals"] for m in msgs)
    fd = sum(1 for m in msgs if m["fd"])
    ext = sum(1 for m in msgs if m["id"] > 0x7FF)
    print(f"DBC: {info['file']}")
    print(f"  节点 {len(info['nodes'])} 个" + (": " + ", ".join(info["nodes"][:20]) if info["nodes"] else ""))
    print(f"  报文 {len(msgs)} 个（CAN FD 标志 {fd}，扩展帧 {ext}），信号 {total_sig} 个")
    for m in msgs[:12]:
        print(f"    0x{m['id']:X} {m['name']} dlc={m['dlc']} sender={m['sender']} signals={m['signals']}")
    if len(msgs) > 12:
        print(f"    ... 还有 {len(msgs) - 12} 个报文")


# ------------------------------------------------------------- inspect matrix
HDR_HINTS = {
    "channel": re.compile(r"(^|[^a-z])(ch|chan|channel)([^a-z]|$)|通道", re.I),
    "bus": re.compile(r"总线|bus|网络|network|通道名称|总线名称", re.I),
    "kind": re.compile(r"类型|kind|type|协议|protocol|can\s*fd|以太网|ethernet", re.I),
    "dbc": re.compile(r"dbc", re.I),
    "msg": re.compile(r"报文|message|msg|帧\s*id|can\s*id", re.I),
    "signal": re.compile(r"信号|signal", re.I),
}


def matrix_sheets(path, sheet=None):
    ext = os.path.splitext(path)[1].lower()
    out = []
    if ext in (".xlsx", ".xlsm"):
        try:
            import openpyxl
        except ImportError:
            print("提示: 未安装 openpyxl，无法读取 xlsx；请 pip install openpyxl 或另存为 CSV。")
            return out
        wb = openpyxl.load_workbook(path, read_only=True, data_only=True)
        names = [sheet] if sheet else wb.sheetnames
        for name in names:
            if name not in wb.sheetnames:
                print(f"提示: 工作表 {name} 不存在，现有: {', '.join(wb.sheetnames)}")
                continue
            ws = wb[name]
            rows = []
            for i, row in enumerate(ws.iter_rows(values_only=True)):
                if i >= 300:
                    break
                rows.append(["" if c is None else str(c).strip() for c in row])
            out.append((name, rows))
        wb.close()
    else:
        rows = []
        with open(path, "r", encoding="utf-8-sig", errors="replace", newline="") as f:
            for i, row in enumerate(csv.reader(f)):
                if i >= 300:
                    break
                rows.append([c.strip() for c in row])
        out.append(("CSV", rows))
    return out


def find_header(rows):
    best, best_score = None, 0
    for i, row in enumerate(rows[:25]):
        score = 0
        for c in row:
            if not c:
                continue
            if HDR_HINTS["channel"].search(c) or HDR_HINTS["bus"].search(c) or HDR_HINTS["msg"].search(c):
                score += 1
        nonempty = sum(1 for c in row if c)
        if score > best_score and nonempty >= 2:
            best, best_score = i, score
    return best


def inspect_matrix(path, sheet=None):
    print(f"矩阵: {os.path.abspath(path)}")
    for name, rows in matrix_sheets(path, sheet):
        rows = [r for r in rows if any(c for c in r)]
        print(f"\n[工作表 {name}] 非空行 {len(rows)}")
        if not rows:
            continue
        hi = find_header(rows)
        if hi is None:
            print("  未识别到表头，前 5 行预览：")
            for r in rows[:5]:
                print("   ", " | ".join(c for c in r if c)[:160])
            continue
        header = rows[hi]
        print(f"  表头行: 第 {hi + 1} 行")
        data = rows[hi + 1:]
        for ci, h in enumerate(header):
            if not h:
                continue
            tags = [k for k, rx in HDR_HINTS.items() if rx.search(h)]
            if not tags:
                continue
            tag = "kind" if "kind" in tags else tags[0]
            vals = []
            seen = set()
            for r in data:
                v = r[ci] if ci < len(r) else ""
                if v and v not in seen:
                    seen.add(v)
                    vals.append(v)
                if len(vals) >= 12:
                    break
            print(f"    [{tag}] 列 {ci + 1} 「{h}」 取值: " + (" / ".join(vals) if vals else "(空)"))


# ------------------------------------------------------------------- validate
def validate_obj(obj, clp_dir=None):
    errors, warnings = [], []
    if not isinstance(obj, dict):
        return ["顶层必须是 JSON 对象"], warnings, []
    name = obj.get("name")
    if not isinstance(name, str) or not name.strip():
        errors.append("name 必须是非空字符串")
    buses = obj.get("buses")
    if not isinstance(buses, list):
        errors.append("buses 必须是数组")
        return errors, warnings, []
    seen_keys = {}
    seen_names = {}
    prev_ch = None
    for i, b in enumerate(buses):
        tag = f"buses[{i}]"
        if not isinstance(b, dict):
            errors.append(f"{tag} 必须是对象")
            continue
        bn = b.get("name")
        if isinstance(bn, str) and bn.strip():
            tag = f"buses[{i}] ({bn})"
            if bn in seen_names:
                warnings.append(f"总线名重复: {bn}（{tag}）")
            seen_names[bn] = i
        else:
            errors.append(f"{tag}.name 必须是非空字符串")
            bn = tag
        ch = b.get("channel")
        if isinstance(ch, bool) or not isinstance(ch, int):
            errors.append(f"{tag}.channel 必须是整数（1–64）")
            ch = None
        elif not (1 <= ch <= 64):
            errors.append(f"{tag}.channel={ch} 超出范围（1–64）")
        kind = b.get("kind")
        if not isinstance(kind, str) or kind not in VALID_KINDS:
            hint = ""
            if isinstance(kind, str) and kind.lower() in KIND_ALIASES:
                hint = f"，应为 {KIND_ALIASES[kind.lower()]}（区分大小写）"
            errors.append(f"{tag}.kind={kind!r} 非法，只能是 Can / CanFd / Eth{hint}")
            kind = None
        dbc = b.get("dbc", "<missing>")
        if dbc == "<missing>":
            errors.append(f"{tag} 缺少 dbc 字段（Eth 写 null）")
            dbc = None
        elif dbc is not None and not isinstance(dbc, str):
            errors.append(f"{tag}.dbc 必须是字符串或 null")
            dbc = None
        elif isinstance(dbc, str) and not dbc.strip():
            errors.append(f"{tag}.dbc 不能是空字符串（Eth 写 null）")
            dbc = None
        if kind == "Eth":
            if dbc is not None:
                errors.append(f"{tag}: Eth 总线 dbc 必须为 null")
        elif kind in ("Can", "CanFd"):
            if dbc is None:
                warnings.append(f"{tag}: 未绑定 DBC，该通道报文将无法解码")
            else:
                p = dbc if os.path.isabs(dbc) else os.path.join(clp_dir or os.getcwd(), dbc.replace("/", os.sep))
                if not os.path.isfile(p):
                    errors.append(f"{tag}: DBC 文件不存在: {dbc}（解析为 {os.path.abspath(p)}）")
        if ch is not None and kind is not None:
            key = (ch, kind == "Eth")
            if key in seen_keys:
                errors.append(f"通道冲突: {tag} 与 {seen_keys[key]} 重复占用 (通道 {ch}, {'ETH' if kind == 'Eth' else 'CAN/CAN FD'})")
            else:
                seen_keys[key] = tag
            if prev_ch is not None and ch < prev_ch:
                warnings.append(f"{tag}: buses 未按 channel 升序排列（应用保存时会自动排序）")
            prev_ch = ch
    if not buses:
        warnings.append("buses 为空，工程没有任何总线")
    if "graph_configs" in obj and not isinstance(obj.get("graph_configs"), list):
        errors.append("graph_configs 必须是数组（可省略；由应用 Graphics 保存生成，脚本会原样保留）")
    validate_cantp(obj, buses, errors, warnings)
    return errors, warnings, buses


def validate_cantp(obj, buses, errors, warnings):
    if "can_tp" not in obj:
        return
    cfg_list = obj.get("can_tp")
    if not isinstance(cfg_list, list):
        errors.append("can_tp 必须是数组（可省略）")
        return
    can_channels = set()
    for b in buses:
        if isinstance(b, dict) and b.get("kind") in ("Can", "CanFd") and is_int(b.get("channel")):
            can_channels.add(b.get("channel"))
    id_owner = {}    # channel -> {id: 描述}
    func_owner = {}  # channel -> {id: 描述}
    names = {}
    for ci, c in enumerate(cfg_list):
        if not isinstance(c, dict):
            errors.append(f"can_tp[{ci}] 必须是对象")
            continue
        raw_name = c.get("name", "")
        if raw_name is None or not isinstance(raw_name, str):
            errors.append(f"can_tp[{ci}].name 必须是字符串")
            raw_name = ""
        disp_name = raw_name.strip() or f"CAN-TP {ci + 1}"
        tag = f"can_tp[{ci}] ({disp_name})"
        if not raw_name.strip():
            warnings.append(f"{tag}: name 为空，应用中会显示为「CAN-TP {ci + 1}」")
        if disp_name in names:
            warnings.append(f"CAN-TP 配置名重复: {disp_name}（{tag}）")
        names[disp_name] = ci
        enabled = c.get("enabled", True)
        if not isinstance(enabled, bool):
            errors.append(f"{tag}.enabled 必须是 true / false")
        ch = c.get("channel", 1)
        if not is_int(ch):
            errors.append(f"{tag}.channel 必须是整数（1–64）")
            ch = None
        elif not (1 <= ch <= 64):
            errors.append(f"{tag}.channel={ch} 超出范围（1–64）")
            ch = None
        elif ch not in can_channels:
            warnings.append(f"{tag}: CH{ch} 未在 buses 中定义为 Can / CanFd 总线，请确认该通道实际承载 CAN-TP 报文")
        extended = c.get("extended", False)
        if not isinstance(extended, bool):
            errors.append(f"{tag}.extended 必须是 true / false")
            extended = False
        groups = c.get("groups", [])
        if not isinstance(groups, list):
            errors.append(f"{tag}.groups 必须是数组")
            continue
        if not groups:
            errors.append(f"{tag}: 至少需要配置第 1 组请求 ID/响应 ID")
            continue
        if len(groups) > MAX_CANTP_GROUPS:
            errors.append(f"{tag}: 最多配置 {MAX_CANTP_GROUPS} 组 ID，当前 {len(groups)} 组")
        max_id = 0x1FFFFFFF if extended else 0x7FF
        bits = "29 位扩展帧 ≤ 1FFFFFFF" if extended else "11 位标准帧 ≤ 7FF"
        for gi, g in enumerate(groups):
            gtag = f"{tag} 第 {gi + 1} 组"
            if not isinstance(g, dict):
                errors.append(f"{gtag} 必须是对象")
                continue
            req = g.get("req_id")
            resp = g.get("resp_id")
            func = g.get("func_id")
            if not is_int(req):
                errors.append(f"{gtag}.req_id 必须是整数（请求 ID，可写十进制或 0x 十六进制）")
                req = None
            if not is_int(resp):
                errors.append(f"{gtag}.resp_id 必须是整数（响应 ID，可写十进制或 0x 十六进制）")
                resp = None
            if func is not None and not is_int(func):
                errors.append(f"{gtag}.func_id 必须是整数或省略（可写十进制或 0x 十六进制）")
                func = None
            for val, kind in ((req, "请求 ID"), (resp, "响应 ID")):
                if val is None:
                    continue
                if val == 0:
                    errors.append(f"{gtag}: {kind} 不能为 0")
                elif not (0 <= val <= max_id):
                    errors.append(f"{gtag}: {kind} 0x{val:X} 超出范围（{bits}）")
            if req is not None and resp is not None and req == resp:
                errors.append(f"{gtag}: 请求 ID 与响应 ID 不能相同（0x{req:X}）")
            func_ok = False
            if func is not None:
                if func == 0:
                    errors.append(f"{gtag}: 功能寻址 ID 不能为 0")
                elif not (0 <= func <= max_id):
                    errors.append(f"{gtag}: 功能寻址 ID 0x{func:X} 超出范围（{bits}）")
                if func == req or func == resp:
                    errors.append(f"{gtag}: 功能寻址 ID 0x{func:X} 不能与本组请求/响应 ID 相同")
                func_ok = 0 < func <= max_id
            if ch is None:
                continue
            if func_ok and func in id_owner.get(ch, {}):
                errors.append(f"{gtag}: 功能寻址 ID 0x{func:X} 与{id_owner[ch][func]}的请求/响应 ID 冲突")
                func_ok = False
            for val, kind in ((req, "请求 ID"), (resp, "响应 ID")):
                if val is None or val == 0 or not (0 <= val <= max_id):
                    continue
                if val in id_owner.get(ch, {}):
                    errors.append(f"{gtag}: {kind} 0x{val:X} 与{id_owner[ch][val]}重复")
                if val in func_owner.get(ch, {}):
                    errors.append(f"{gtag}: {kind} 0x{val:X} 与{func_owner[ch][val]}的功能寻址 ID 冲突")
            if req is not None and 0 < req <= max_id:
                id_owner.setdefault(ch, {})[req] = f"{gtag}请求 ID"
            if resp is not None and 0 < resp <= max_id:
                id_owner.setdefault(ch, {})[resp] = f"{gtag}响应 ID"
            if func_ok:
                func_owner.setdefault(ch, {}).setdefault(func, gtag)


def fmt_hex(v):
    return f"0x{v:X}" if is_int(v) else str(v)


def print_validation(path, obj, errors, warnings):
    buses = obj.get("buses") if isinstance(obj, dict) else None
    if isinstance(buses, list) and isinstance(obj.get("name"), str):
        print(f"工程名: {obj['name']}")
    if isinstance(buses, list):
        for b in buses:
            if isinstance(b, dict):
                ch = b.get("channel")
                print(f"  CH{ch}  {b.get('kind')}  {b.get('name')}  dbc={b.get('dbc')}")
    can_tp = obj.get("can_tp") if isinstance(obj, dict) else None
    if isinstance(can_tp, list) and can_tp:
        print(f"CAN-TP 配置: {len(can_tp)} 条")
        for i, c in enumerate(can_tp):
            if not isinstance(c, dict):
                continue
            name = c.get("name") if isinstance(c.get("name"), str) and c.get("name").strip() else f"CAN-TP {i + 1}"
            state = "禁用" if c.get("enabled", True) is False else "启用"
            mode = "29 位扩展帧" if c.get("extended") is True else "11 位标准帧"
            print(f"  CAN-TP {i + 1}: CH{c.get('channel', 1)}  {mode}  {name}  [{state}]")
            groups = c.get("groups") if isinstance(c.get("groups"), list) else []
            for gi, g in enumerate(groups):
                if not isinstance(g, dict):
                    continue
                line = f"    第 {gi + 1} 组: 请求 {fmt_hex(g.get('req_id'))} -> 响应 {fmt_hex(g.get('resp_id'))}"
                if g.get("func_id") is not None:
                    line += f"  功能 {fmt_hex(g.get('func_id'))}"
                print(line)
    graph_configs = obj.get("graph_configs") if isinstance(obj, dict) else None
    if isinstance(graph_configs, list) and graph_configs:
        print(f"Graphics 曲线配置: {len(graph_configs)} 个（由应用保存，脚本原样保留）")
    for w in warnings:
        print(f"  警告: {w}")
    for e in errors:
        print(f"  错误: {e}")
    if errors:
        print(f"校验失败: {len(errors)} 个错误，{len(warnings)} 个警告 -> {path}")
        return False
    print(f"校验通过: 0 个错误，{len(warnings)} 个警告 -> {path}")
    return True


def load_json(path):
    try:
        with open(path, "r", encoding="utf-8-sig") as f:
            return json.load(f), None
    except FileNotFoundError:
        return None, f"文件不存在: {path}"
    except json.JSONDecodeError as e:
        return None, f"JSON 语法错误: 第 {e.lineno} 行第 {e.colno} 列: {e.msg}"
    except UnicodeDecodeError as e:
        return None, f"编码错误（需要 UTF-8）: {e}"


# ---------------------------------------------------------------------- build
def cmd_inspect(args):
    if not args.dbc and not args.matrix:
        print("请至少提供 --dbc 或 --matrix")
        return 2
    for p in (args.dbc or []) + ([args.matrix] if args.matrix else []):
        if not os.path.isfile(p):
            print(f"文件不存在: {p}")
            return 2
    for d in args.dbc or []:
        print_dbc(inspect_dbc(d))
        print()
    if args.matrix:
        inspect_matrix(args.matrix, args.sheet)
    return 0


def parse_hex_id(s):
    t = s.strip()
    if not t:
        raise ValueError("为空")
    t2 = t[2:] if t.lower().startswith("0x") else t
    if not t2:
        raise ValueError("不是有效的十六进制数")
    try:
        v = int(t2, 16)
    except ValueError:
        raise ValueError("不是有效的十六进制数")
    if v < 0:
        raise ValueError("不能为负数")
    return v


def parse_cantp_spec(spec):
    parts = spec.split("|")
    if len(parts) != 4:
        return None, '格式应为 "名称|通道号|地址类型|请求ID,响应ID[,功能ID];..."'
    name, ch_s, addr_s, groups_s = (x.strip() for x in parts)
    try:
        ch = int(ch_s)
    except ValueError:
        return None, f"通道号必须是整数: {ch_s!r}"
    addr_l = addr_s.lower()
    if addr_l in EXT_ALIASES:
        extended = True
    elif addr_l in STD_ALIASES:
        extended = False
    else:
        return None, f"地址类型应为 standard/11 或 extended/29: {addr_s!r}"
    tokens = [g.strip() for g in groups_s.split(";") if g.strip()]
    if not tokens:
        return None, "至少需要一组 \"请求ID,响应ID[,功能ID]\""
    groups = []
    for gi, token in enumerate(tokens):
        fields = [x.strip() for x in token.split(",")]
        if len(fields) not in (2, 3) or not fields[0] or not fields[1]:
            return None, f"第 {gi + 1} 组格式应为 \"请求ID,响应ID[,功能ID]\"，收到: {token!r}"
        try:
            req = parse_hex_id(fields[0])
            resp = parse_hex_id(fields[1])
            func = parse_hex_id(fields[2]) if (len(fields) == 3 and fields[2]) else None
        except ValueError as e:
            return None, f"第 {gi + 1} 组 ID（{e}），注意 ID 按十六进制解析（0x 可省）: {token!r}"
        g = {"req_id": req, "resp_id": resp}
        if func is not None:
            g["func_id"] = func
        groups.append(g)
    return {"enabled": True, "name": name, "channel": ch, "extended": extended, "groups": groups}, None


def cmd_build(args):
    if args.spec:
        obj, err = load_json(args.spec)
        if err:
            print(err)
            return 2
        if not isinstance(obj, dict):
            print("spec.json 顶层必须是 JSON 对象")
            return 2
        if args.name:
            obj["name"] = args.name
        if not isinstance(obj.get("buses"), list):
            print("spec.json 中 buses 必须是数组")
            return 2
        if "can_tp" in obj and not isinstance(obj.get("can_tp"), list):
            print("spec.json 中 can_tp 必须是数组")
            return 2
    else:
        obj = {"name": args.name or "", "buses": []}
    for spec in args.bus or []:
        parts = spec.split("|")
        if len(parts) != 4:
            print(f"--bus 格式应为 \"总线名|通道号|类型|DBC路径\"，收到: {spec}")
            return 2
        bname, ch_s, kind_s, dbc_s = (x.strip() for x in parts)
        try:
            ch = int(ch_s)
        except ValueError:
            print(f"通道号必须是整数: {spec}")
            return 2
        kind = KIND_ALIASES.get(kind_s.lower(), kind_s)
        dbc = None if (not dbc_s or dbc_s.lower() in ("null", "none")) else dbc_s
        obj["buses"].append({"name": bname, "channel": ch, "kind": kind, "dbc": dbc})
    for spec in args.cantp or []:
        cfg, err = parse_cantp_spec(spec)
        if err:
            print(f"--cantp 格式错误: {err}；收到: {spec}")
            return 2
        obj.setdefault("can_tp", []).append(cfg)
    if not obj.get("name"):
        print("缺少工程名：请用 --name 指定，或在 spec.json 中提供 name")
        return 2
    out = os.path.abspath(args.output)
    out_dir = os.path.dirname(out)
    if not os.path.isdir(out_dir):
        print(f"输出目录不存在: {out_dir}")
        return 2
    if args.relativize:
        for b in obj["buses"]:
            if isinstance(b, dict) and isinstance(b.get("dbc"), str) and os.path.isabs(b["dbc"]):
                b["dbc"] = os.path.relpath(b["dbc"], out_dir).replace("\\", "/")
    try:
        obj["buses"].sort(key=lambda b: b.get("channel", 0))
    except (TypeError, AttributeError):
        pass
    errors, warnings, _ = validate_obj(obj, out_dir)
    if errors:
        for w in warnings:
            print(f"  警告: {w}")
        for e in errors:
            print(f"  错误: {e}")
        print("校验失败，未写入文件。请修正参数后重试。")
        return 1
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(obj, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print("已生成:", out)
    print_validation(out, obj, errors, warnings)
    return 0


def cmd_validate(args):
    for p in args.files:
        obj, err = load_json(p)
        if err:
            print(f"错误: {err} -> {p}")
            print("校验失败")
            return 1
        errors, warnings, _ = validate_obj(obj, os.path.dirname(os.path.abspath(p)))
        ok = print_validation(p, obj, errors, warnings)
        print()
        if not ok:
            return 1
    return 0


def main():
    ap = argparse.ArgumentParser(description="CANLog Studio .clp helper")
    sub = ap.add_subparsers(dest="cmd", required=True)

    pi = sub.add_parser("inspect", help="扫描 DBC 与通信矩阵，输出候选映射信息")
    pi.add_argument("--dbc", action="append", help="DBC 文件路径，可重复")
    pi.add_argument("--matrix", help="通信矩阵 .xlsx / .xlsm / .csv")
    pi.add_argument("--sheet", help="矩阵工作表名（xlsx 可选）")
    pi.set_defaults(func=cmd_inspect)

    pb = sub.add_parser("build", help="生成 .clp 并自动校验")
    pb.add_argument("--name", help="工程名")
    pb.add_argument("-o", "--output", required=True, help="输出 .clp 路径")
    pb.add_argument("--bus", action="append", help='总线定义 "总线名|通道号|类型|DBC路径"，可重复；Eth 的 DBC 段留空')
    pb.add_argument("--cantp", action="append", help='可选 CAN-TP 配置 "名称|通道号|寻址|请求ID,响应ID[,功能ID];组2..."，可重复；寻址写 standard/extended 或 11/29，ID 按十六进制（0x 可省）')
    pb.add_argument("--spec", help='从 spec.json 读取 {"name", "buses", "can_tp", "graph_configs"}，可再追加 --bus / --cantp')
    pb.add_argument("--relativize", action="store_true", help="把绝对 DBC 路径转为相对输出目录的路径")
    pb.set_defaults(func=cmd_build)

    pv = sub.add_parser("validate", help="校验 .clp 文件")
    pv.add_argument("files", nargs="+", help=".clp 文件路径")
    pv.set_defaults(func=cmd_validate)

    args = ap.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())

use canlog_core::dbc::Database;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Message,
    Signal,
    Node,
    Attribute,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Message => "报文",
            Kind::Signal => "信号",
            Kind::Node => "节点",
            Kind::Attribute => "属性",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub context: String,
    pub message: Option<usize>,
    pub signal: Option<usize>,
    pub node: Option<usize>,
    pub attr: Option<usize>,
    name_lc: String,
    name_norm: String,
    context_lc: String,
}

impl Item {
    fn new(
        kind: Kind,
        name: String,
        context: String,
        message: Option<usize>,
        signal: Option<usize>,
        node: Option<usize>,
        attr: Option<usize>,
    ) -> Self {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let context = context.split_whitespace().collect::<Vec<_>>().join(" ");
        let name_lc = name.to_lowercase();
        let name_norm = normalize_str(&name_lc);
        let context_lc = context.to_lowercase();
        Item {
            kind,
            name,
            context,
            message,
            signal,
            node,
            attr,
            name_lc,
            name_norm,
            context_lc,
        }
    }
}

fn normalize_str(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub fn build_items(db: &Database) -> Vec<Item> {
    let mut items = Vec::new();
    for (ni, n) in db.nodes.iter().enumerate() {
        items.push(Item::new(
            Kind::Node,
            n.name.clone(),
            n.comment.clone(),
            None,
            None,
            Some(ni),
            None,
        ));
    }
    for (mi, m) in db.messages.iter().enumerate() {
        let mut ctx_parts: Vec<String> = Vec::new();
        ctx_parts.push(format!(
            "0x{:X}{}",
            m.id,
            if m.extended { " 扩展帧" } else { "" }
        ));
        if !m.sender.is_empty() {
            ctx_parts.push(format!("发送者 {}", m.sender));
        }
        if !m.comment.is_empty() {
            ctx_parts.push(m.comment.clone());
        }
        items.push(Item::new(
            Kind::Message,
            m.name.clone(),
            ctx_parts.join(" · "),
            Some(mi),
            None,
            None,
            None,
        ));
        for (si, s) in m.signals.iter().enumerate() {
            let mut parts: Vec<String> = Vec::new();
            parts.push(m.name.clone());
            if !s.unit.is_empty() {
                parts.push(format!("单位 {}", s.unit));
            }
            if !s.comment.is_empty() {
                parts.push(s.comment.clone());
            }
            for (k, v) in &s.value_table {
                parts.push(format!("{k}={v}"));
            }
            if !s.receivers.is_empty() {
                parts.push(format!("接收 {}", s.receivers.join(",")));
            }
            items.push(Item::new(
                Kind::Signal,
                s.name.clone(),
                parts.join(" · "),
                Some(mi),
                Some(si),
                None,
                None,
            ));
        }
    }
    for (ai, d) in db.attr_defs.iter().enumerate() {
        let mut parts: Vec<String> = Vec::new();
        parts.push(format!(
            "作用域 {}",
            if d.object.is_empty() {
                "网络"
            } else {
                d.object.as_str()
            }
        ));
        parts.push(d.value_type.clone());
        if d.has_default {
            parts.push(format!("默认 {}", d.default));
        }
        if !d.enum_values.is_empty() {
            parts.push(d.enum_values.join(","));
        }
        items.push(Item::new(
            Kind::Attribute,
            d.name.clone(),
            parts.join(" · "),
            None,
            None,
            None,
            Some(ai),
        ));
    }
    items
}

pub struct ParsedQuery {
    pub kind: Option<Kind>,
    pub text: String,
}

pub fn parse_query(raw: &str) -> ParsedQuery {
    let trimmed = raw.trim_start();
    let mut kind = None;
    let mut rest = trimmed;
    if let Some((prefix, after)) = trimmed.split_once(':') {
        let p = prefix.trim().to_ascii_lowercase();
        let k = match p.as_str() {
            "m" | "msg" | "message" => Some(Kind::Message),
            "s" | "sig" | "signal" => Some(Kind::Signal),
            "n" | "node" => Some(Kind::Node),
            "a" | "attr" | "attribute" => Some(Kind::Attribute),
            _ => None,
        };
        if let Some(k) = k {
            kind = Some(k);
            rest = after.trim_start();
        }
    }
    ParsedQuery {
        kind,
        text: rest.trim().to_string(),
    }
}

fn char_index(b: u8) -> Option<usize> {
    match b {
        b'a'..=b'z' => Some((b - b'a') as usize),
        b'0'..=b'9' => Some(26 + (b - b'0') as usize),
        _ => None,
    }
}

struct Prepared {
    lc: String,
    qn: String,
    tokens: Vec<String>,
    max_d: usize,
    q_hist: [u16; 36],
}

impl Prepared {
    fn new(raw: &str) -> Self {
        let lc = raw.trim().to_lowercase();
        let qn = normalize_str(&lc);
        let mut tokens: Vec<String> = Vec::new();
        let split_count = raw
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .count();
        if split_count > 1 {
            for s in raw.split(|c: char| !c.is_alphanumeric()) {
                if s.is_empty() {
                    continue;
                }
                let t = normalize_str(&s.to_lowercase());
                if !t.is_empty() {
                    tokens.push(t);
                }
            }
        }
        let max_d = match qn.len() {
            0..=3 => 0,
            4..=5 => 1,
            6..=8 => 2,
            9..=14 => 3,
            _ => 4,
        };
        let mut q_hist = [0u16; 36];
        if qn.is_ascii() {
            for &b in qn.as_bytes() {
                if let Some(i) = char_index(b) {
                    q_hist[i] += 1;
                }
            }
        }
        Prepared {
            lc,
            qn,
            tokens,
            max_d,
            q_hist,
        }
    }
}

struct Scratch {
    prev: Vec<usize>,
    cur: Vec<usize>,
    hist: [u16; 36],
}

impl Scratch {
    fn new() -> Self {
        Scratch {
            prev: Vec::with_capacity(96),
            cur: Vec::with_capacity(96),
            hist: [0u16; 36],
        }
    }
}

fn subsequence_score(q: &[u8], t: &[u8]) -> Option<f64> {
    if q.is_empty() || q.len() > t.len() {
        return None;
    }
    let mut qi = 0usize;
    let mut first = 0usize;
    let mut last: Option<usize> = None;
    let mut runs = 0.0f64;
    for (ti, &tc) in t.iter().enumerate() {
        if qi < q.len() && tc == q[qi] {
            if qi == 0 {
                first = ti;
            }
            if let Some(l) = last {
                if ti == l + 1 {
                    runs += 1.0;
                }
            }
            last = Some(ti);
            qi += 1;
            if qi == q.len() {
                break;
            }
        }
    }
    if qi != q.len() {
        return None;
    }
    let gap = (t.len() - q.len()) as f64;
    Some((635.0 + runs * 9.0 - first as f64 * 1.5 - gap * 0.4).clamp(360.0, 740.0))
}

fn hist_ok(p: &Prepared, t: &[u8], sc: &mut Scratch) -> bool {
    if !t.is_ascii() || !p.qn.is_ascii() {
        return true;
    }
    let mut touched = 0u64;
    for &b in t {
        if let Some(i) = char_index(b) {
            if p.q_hist[i] > 0 {
                sc.hist[i] += 1;
                touched |= 1u64 << i;
            }
        }
    }
    let mut common = 0usize;
    while touched != 0 {
        let i = touched.trailing_zeros() as usize;
        touched &= touched - 1;
        let c = sc.hist[i].min(p.q_hist[i]) as usize;
        common += c;
        sc.hist[i] = 0;
    }
    common + p.max_d >= p.qn.len()
}

fn lev_full(a: &[u8], b: &[u8], max_d: usize, sc: &mut Scratch) -> Option<usize> {
    let n = a.len();
    let m = b.len();
    if n.abs_diff(m) > max_d {
        return None;
    }
    if n == 0 || m == 0 {
        return Some(n.max(m));
    }
    sc.prev.clear();
    sc.prev.extend(0..=m);
    sc.cur.clear();
    sc.cur.resize(m + 1, 0);
    for i in 1..=n {
        sc.cur[0] = i;
        let mut row_min = i;
        let ai = a[i - 1];
        let (prev, cur) = (&sc.prev, &mut sc.cur);
        for j in 1..=m {
            let cost = (ai != b[j - 1]) as usize;
            let v = (prev[j] + 1)
                .min(cur[j - 1] + 1)
                .min(prev[j - 1] + cost);
            cur[j] = v;
            if v < row_min {
                row_min = v;
            }
        }
        if row_min > max_d {
            return None;
        }
        std::mem::swap(&mut sc.prev, &mut sc.cur);
    }
    if sc.prev[m] <= max_d {
        Some(sc.prev[m])
    } else {
        None
    }
}

fn lev_substr(a: &[u8], b: &[u8], max_d: usize, sc: &mut Scratch) -> Option<usize> {
    let n = a.len();
    let m = b.len();
    if n == 0 || n > m + max_d {
        return None;
    }
    if m == 0 {
        return if n <= max_d { Some(n) } else { None };
    }
    sc.prev.clear();
    sc.prev.resize(m + 1, 0);
    sc.cur.clear();
    sc.cur.resize(m + 1, 0);
    let mut best = usize::MAX;
    for i in 1..=n {
        sc.cur[0] = i;
        let mut row_min = i;
        let ai = a[i - 1];
        let (prev, cur) = (&sc.prev, &mut sc.cur);
        for j in 1..=m {
            let cost = (ai != b[j - 1]) as usize;
            let v = (prev[j] + 1)
                .min(cur[j - 1] + 1)
                .min(prev[j - 1] + cost);
            cur[j] = v;
            if v < row_min {
                row_min = v;
            }
        }
        if row_min > max_d {
            return None;
        }
        std::mem::swap(&mut sc.prev, &mut sc.cur);
        best = row_min;
    }
    if best <= max_d {
        Some(best)
    } else {
        None
    }
}

fn score_name_prepared(
    p: &Prepared,
    name_lc: &str,
    name_norm: &str,
    sc: &mut Scratch,
) -> Option<f64> {
    if p.lc.is_empty() {
        return Some(0.0);
    }
    if name_lc == p.lc {
        return Some(1000.0);
    }
    if name_lc.starts_with(&p.lc) {
        let tl = name_lc.len();
        return Some((920.0 - tl.saturating_sub(p.lc.len()).min(60) as f64 * 0.25).max(800.0));
    }
    if let Some(pos) = name_lc.find(&p.lc) {
        let tl = name_lc.len();
        return Some(
            (850.0 - pos as f64 * 1.2 - tl.saturating_sub(p.lc.len()).min(80) as f64 * 0.08)
                .max(760.0),
        );
    }
    if !p.qn.is_empty() && !name_norm.is_empty() {
        if let Some(s) = subsequence_score(p.qn.as_bytes(), name_norm.as_bytes()) {
            return Some(s);
        }
    }
    if p.tokens.len() > 1 && p.tokens.iter().all(|tok| name_norm.contains(tok.as_str())) {
        return Some(640.0);
    }
    if p.max_d == 0 {
        return None;
    }
    let tn = name_norm.as_bytes();
    if tn.len() > 80 || !p.qn.is_ascii() || !tn.is_ascii() {
        return None;
    }
    if !hist_ok(p, tn, sc) {
        return None;
    }
    let qn = p.qn.as_bytes();
    if let Some(d) = lev_full(qn, tn, p.max_d, sc) {
        let max_len = qn.len().max(tn.len()) as f64;
        let sim = 1.0 - d as f64 / max_len;
        return Some((450.0 + sim * 170.0).clamp(450.0, 620.0));
    }
    if tn.len() > qn.len() + p.max_d {
        if let Some(d) = lev_substr(qn, tn, p.max_d, sc) {
            let sim = 1.0 - d as f64 / qn.len().max(3) as f64;
            let sc_val = 455.0 + sim * 150.0;
            return Some(sc_val.clamp(450.0, 620.0));
        }
    }
    None
}

fn score_context_prepared(p: &Prepared, context_lc: &str) -> Option<f64> {
    if context_lc.is_empty() || p.lc.is_empty() {
        return None;
    }
    let pos = context_lc.find(&p.lc)?;
    let token_bonus = if !p.tokens.is_empty()
        && p.tokens.iter().all(|tok| context_lc.contains(tok.as_str()))
    {
        30.0
    } else {
        0.0
    };
    Some((520.0 + token_bonus - pos as f64 * 0.15).clamp(430.0, 560.0))
}

pub fn search(items: &[Item], raw: &str, limit: usize) -> (Vec<usize>, f32) {
    let started = std::time::Instant::now();
    let pq = parse_query(raw);
    let mut scored: Vec<(f64, usize)> = Vec::new();
    if pq.text.is_empty() {
        if let Some(k) = pq.kind {
            for (i, it) in items.iter().enumerate() {
                if it.kind == k {
                    scored.push((0.0, i));
                    if scored.len() >= limit {
                        break;
                    }
                }
            }
        }
        let ms = started.elapsed().as_secs_f32() * 1000.0;
        return (scored.into_iter().map(|(_, i)| i).collect(), ms);
    }
    let prepared = Prepared::new(&pq.text);
    let mut scratch = Scratch::new();
    for (i, it) in items.iter().enumerate() {
        if let Some(k) = pq.kind {
            if it.kind != k {
                continue;
            }
        }
        let mut best = score_name_prepared(&prepared, &it.name_lc, &it.name_norm, &mut scratch);
        if best.map_or(true, |s| s < 600.0) {
            if let Some(cs) = score_context_prepared(&prepared, &it.context_lc) {
                best = Some(best.map_or(cs, |b| b.max(cs)));
            }
        }
        if let Some(s) = best {
            scored.push((s, i));
        }
    }
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.truncate(limit);
    let ms = started.elapsed().as_secs_f32() * 1000.0;
    (scored.into_iter().map(|(_, i)| i).collect(), ms)
}

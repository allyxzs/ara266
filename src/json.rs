//! JSON mínimo (só std): parser + serialização, suficiente p/ entrada/saída local.
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Nulo, Bool(bool), Num(f64), Txt(String), Lista(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn get(&self, k: &str) -> Option<&Json> { if let Json::Obj(m) = self { m.get(k) } else { None } }
    pub fn txt(&self) -> &str { if let Json::Txt(s) = self { s } else { "" } }
    pub fn num(&self) -> f64 { if let Json::Num(n) = self { *n } else { 0.0 } }
    pub fn lista(&self) -> &[Json] { if let Json::Lista(l) = self { l } else { &[] } }
    pub fn obj(pares: Vec<(&str, Json)>) -> Json {
        Json::Obj(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn render(&self) -> String {
        match self {
            Json::Nulo => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{:.2}", n) },
            Json::Txt(s) => format!("\"{}\"", escapar(s)),
            Json::Lista(l) => format!("[{}]", l.iter().map(|x| x.render()).collect::<Vec<_>>().join(",")),
            Json::Obj(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("\"{}\":{}", escapar(k), v.render())).collect::<Vec<_>>().join(",")),
        }
    }
}
fn escapar(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n") }
pub fn parse(s: &str) -> Result<Json, String> {
    let b: Vec<char> = s.chars().collect(); let mut i = 0usize;
    let v = valor(&b, &mut i)?; espacos(&b, &mut i);
    if i != b.len() { return Err("conteúdo extra após o JSON".into()); }
    Ok(v)
}
fn espacos(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn valor(b: &[char], i: &mut usize) -> Result<Json, String> {
    espacos(b, i);
    match b.get(*i) {
        Some('{') => { *i += 1; let mut m = BTreeMap::new(); espacos(b, i);
            if b.get(*i) == Some(&'}') { *i += 1; return Ok(Json::Obj(m)); }
            loop { let k = match valor(b, i)? { Json::Txt(t) => t, _ => return Err("chave deve ser texto".into()) };
                espacos(b, i); if b.get(*i) != Some(&':') { return Err("esperava ':'".into()); } *i += 1;
                m.insert(k, valor(b, i)?); espacos(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some('}') => { *i += 1; break; } _ => return Err("esperava ',' ou '}'".into()) } }
            Ok(Json::Obj(m)) }
        Some('[') => { *i += 1; let mut l = Vec::new(); espacos(b, i);
            if b.get(*i) == Some(&']') { *i += 1; return Ok(Json::Lista(l)); }
            loop { l.push(valor(b, i)?); espacos(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some(']') => { *i += 1; break; } _ => return Err("esperava ',' ou ']'".into()) } }
            Ok(Json::Lista(l)) }
        Some('"') => { *i += 1; let mut t = String::new();
            while let Some(c) = b.get(*i) { *i += 1; match c {
                '"' => return Ok(Json::Txt(t)),
                '\\' => { let e = b.get(*i).copied().unwrap_or(' '); *i += 1;
                    t.push(match e { 'n' => '\n', 't' => '\t', 'r' => '\r', 'u' => {
                        let hex: String = b[*i..(*i + 4).min(b.len())].iter().collect(); *i += 4;
                        char::from_u32(u32::from_str_radix(&hex, 16).unwrap_or(0xfffd)).unwrap_or('\u{fffd}') }
                        outro => outro }); }
                outro => t.push(*outro), } }
            Err("texto não fechado".into()) }
        Some(c) if c.is_ascii_digit() || *c == '-' => { let ini = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || ".-+eE".contains(b[*i])) { *i += 1; }
            b[ini..*i].iter().collect::<String>().parse::<f64>().map(Json::Num).map_err(|_| "número inválido".to_string()) }
        Some(_) => { let resto: String = b[*i..].iter().take(5).collect();
            if resto.starts_with("true") { *i += 4; Ok(Json::Bool(true)) }
            else if resto.starts_with("false") { *i += 5; Ok(Json::Bool(false)) }
            else if resto.starts_with("null") { *i += 4; Ok(Json::Nulo) }
            else { Err("valor JSON inválido".into()) } }
        None => Err("JSON vazio".into()),
    }
}

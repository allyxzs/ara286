// ARA 286 · Crises & Solidariedade — núcleo local, só std.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json { Nulo, Bool(bool), Num(f64), Txt(String), Lista(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn get(&self, k: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.iter().find(|(c, _)| c == k).map(|(_, v)| v) } else { None }
    }
    pub fn txt(&self, k: &str) -> String {
        match self.get(k) { Some(Json::Txt(s)) => s.clone(), _ => String::new() }
    }
    pub fn num(&self, k: &str, padrao: f64) -> f64 {
        match self.get(k) { Some(Json::Num(n)) => *n, _ => padrao }
    }
    pub fn lista(&self, k: &str) -> Vec<Json> {
        match self.get(k) { Some(Json::Lista(l)) => l.clone(), _ => vec![] }
    }
}

pub fn parse_json(s: &str) -> Result<Json, String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    fn espaco(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
    fn valor(b: &[char], i: &mut usize) -> Result<Json, String> {
        espaco(b, i);
        if *i >= b.len() { return Err("JSON vazio".into()); }
        match b[*i] {
            '{' => { *i += 1; let mut m = vec![]; espaco(b, i);
                if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
                loop { let k = match valor(b, i)? { Json::Txt(t) => t, _ => return Err("chave deve ser texto".into()) };
                    espaco(b, i); if *i >= b.len() || b[*i] != ':' { return Err("esperado ':'".into()); } *i += 1;
                    let v = valor(b, i)?; m.push((k, v)); espaco(b, i);
                    if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                    if *i < b.len() && b[*i] == '}' { *i += 1; break; }
                    return Err("esperado ',' ou '}'".into()); }
                Ok(Json::Obj(m)) }
            '[' => { *i += 1; let mut l = vec![]; espaco(b, i);
                if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Lista(l)); }
                loop { l.push(valor(b, i)?); espaco(b, i);
                    if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                    if *i < b.len() && b[*i] == ']' { *i += 1; break; }
                    return Err("esperado ',' ou ']'".into()); }
                Ok(Json::Lista(l)) }
            '"' => { *i += 1; let mut t = String::new();
                while *i < b.len() && b[*i] != '"' {
                    if b[*i] == '\\' { *i += 1; if *i >= b.len() { break; }
                        match b[*i] { 'n' => t.push('\n'), 't' => t.push('\t'), 'r' => t.push('\r'),
                            'u' => { let hex: String = b.iter().skip(*i + 1).take(4).collect();
                                if let Ok(n) = u32::from_str_radix(&hex, 16) { if let Some(c) = char::from_u32(n) { t.push(c); } }
                                *i += 4; }
                            c => t.push(c) } }
                    else { t.push(b[*i]); }
                    *i += 1; }
                *i += 1; Ok(Json::Txt(t)) }
            't' => { *i += 4; Ok(Json::Bool(true)) }
            'f' => { *i += 5; Ok(Json::Bool(false)) }
            'n' => { *i += 4; Ok(Json::Nulo) }
            _ => { let ini = *i;
                while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
                let t: String = b[ini..*i].iter().collect();
                t.parse::<f64>().map(Json::Num).map_err(|_| format!("número inválido: {t}")) }
        }
    }
    let v = valor(&b, &mut i)?; espaco(&b, &mut i);
    if i != b.len() { return Err("lixo após o JSON".into()); }
    Ok(v)
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn mascarar(s: &str) -> String {
    s.split_whitespace().map(|p| {
        let baixo = p.to_lowercase();
        if p.contains('@') { "[e-mail mascarado]".to_string() }
        else if baixo.starts_with("token=") || baixo.starts_with("senha=") || baixo.starts_with("segredo=") {
            format!("{}=[mascarado]", p.split('=').next().unwrap_or("segredo"))
        } else if p.chars().filter(|c| c.is_ascii_digit()).count() >= 10 && p.chars().all(|c| c.is_ascii_digit() || "()+-".contains(c)) {
            "[telefone mascarado]".to_string()
        } else { p.to_string() }
    }).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug)]
struct Pedido { id: String, tipo: String, urgencia: i64, pessoas: i64, quantidade: i64, bairro: String, descricao: String }
#[derive(Clone, Debug)]
struct Oferta { id: String, tipo: String, quantidade: i64, bairro: String, voluntario: String }

pub fn organizar(dados: &Json) -> Result<String, String> {
    let mut pedidos: Vec<Pedido> = dados.lista("pedidos").iter().map(|p| Pedido {
        id: mascarar(&p.txt("id")), tipo: p.txt("tipo").to_lowercase(),
        urgencia: (p.num("urgencia", 3.0) as i64).clamp(1, 5),
        pessoas: (p.num("pessoas", 1.0) as i64).max(1),
        quantidade: (p.num("quantidade", p.num("pessoas", 1.0)) as i64).max(1),
        bairro: mascarar(&p.txt("bairro")), descricao: mascarar(&p.txt("descricao")),
    }).collect();
    let mut ofertas: Vec<Oferta> = dados.lista("ofertas").iter().map(|o| Oferta {
        id: mascarar(&o.txt("id")), tipo: o.txt("tipo").to_lowercase(),
        quantidade: (o.num("quantidade", 0.0) as i64).max(0),
        bairro: mascarar(&o.txt("bairro")), voluntario: mascarar(&o.txt("voluntario")),
    }).collect();
    if pedidos.is_empty() && ofertas.is_empty() { return Err("informe pedidos e/ou ofertas".into()); }
    pedidos.sort_by(|a, b| b.urgencia.cmp(&a.urgencia).then(b.pessoas.cmp(&a.pessoas)).then(a.id.cmp(&b.id)));
    let total_pedido: i64 = pedidos.iter().map(|p| p.quantidade).sum();
    let mut alocacoes: Vec<String> = vec![];
    let mut pendentes: Vec<String> = vec![];
    let mut rotas: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut atendido = 0i64;
    for p in &pedidos {
        let mut falta = p.quantidade;
        // mesmo bairro primeiro, depois maior oferta; desempate por id (determinístico)
        let mut idx: Vec<usize> = (0..ofertas.len()).filter(|&i| ofertas[i].tipo == p.tipo && ofertas[i].quantidade > 0).collect();
        idx.sort_by(|&a, &b| {
            let ba = if ofertas[a].bairro == p.bairro { 0 } else { 1 };
            let bb = if ofertas[b].bairro == p.bairro { 0 } else { 1 };
            ba.cmp(&bb).then(ofertas[b].quantidade.cmp(&ofertas[a].quantidade)).then(ofertas[a].id.cmp(&ofertas[b].id))
        });
        for i in idx {
            if falta <= 0 { break; }
            let usa = falta.min(ofertas[i].quantidade);
            ofertas[i].quantidade -= usa; falta -= usa; atendido += usa;
            *rotas.entry((ofertas[i].bairro.clone(), p.bairro.clone())).or_insert(0) += usa;
            alocacoes.push(format!(
                "{{\"pedido\":\"{}\",\"oferta\":\"{}\",\"tipo\":\"{}\",\"quantidade\":{},\"urgencia\":{},\"de\":\"{}\",\"para\":\"{}\",\"voluntario\":\"{}\"}}",
                esc(&p.id), esc(&ofertas[i].id), esc(&p.tipo), usa, p.urgencia,
                esc(&ofertas[i].bairro), esc(&p.bairro), esc(&ofertas[i].voluntario)));
        }
        if falta > 0 {
            pendentes.push(format!(
                "{{\"pedido\":\"{}\",\"tipo\":\"{}\",\"urgencia\":{},\"pessoas\":{},\"faltam\":{},\"bairro\":\"{}\",\"descricao\":\"{}\"}}",
                esc(&p.id), esc(&p.tipo), p.urgencia, p.pessoas, falta, esc(&p.bairro), esc(&p.descricao)));
        }
    }
    let rotas_txt: Vec<String> = rotas.iter().enumerate().map(|(i, ((de, para), q))| format!(
        "{{\"rota\":\"R{}\",\"de\":\"{}\",\"para\":\"{}\",\"quantidade\":{},\"nota\":\"rota fictícia de simulação local, sem mapa nem endereço real\"}}",
        i + 1, esc(de), esc(para), q)).collect();
    let cobertura = if total_pedido > 0 { atendido * 100 / total_pedido } else { 100 };
    Ok(format!(
        "{{\"agente\":\"ara286\",\"totais\":{{\"pedidos\":{},\"ofertas\":{},\"unidades_pedidas\":{},\"unidades_atendidas\":{},\"cobertura_pct\":{},\"pendentes\":{}}},\"alocacoes\":[{}],\"pendentes\":[{}],\"rotas_ficticias\":[{}],\"ressalva\":\"Organização local de ajuda entre pessoas; em emergência real ligue 193 (Bombeiros), 192 (SAMU) ou 190 (Polícia). Rotas são fictícias e nenhum dado sai da máquina.\",\"privacidade\":\"simulação local; contatos e segredos mascarados\"}}",
        pedidos.len(), ofertas.len(), total_pedido, atendido, cobertura, pendentes.len(),
        alocacoes.join(","), pendentes.join(","), rotas_txt.join(",")))
}

pub fn demo_dados() -> Json {
    parse_json(r#"{"pedidos":[
      {"id":"P1","tipo":"agua","urgencia":5,"pessoas":12,"quantidade":24,"bairro":"Vila Rio (fictício)","descricao":"famílias sem água potável"},
      {"id":"P2","tipo":"alimento","urgencia":4,"pessoas":8,"quantidade":16,"bairro":"Alto da Serra (fictício)","descricao":"cestas básicas"},
      {"id":"P3","tipo":"abrigo","urgencia":5,"pessoas":5,"quantidade":5,"bairro":"Vila Rio (fictício)","descricao":"colchões para a noite"},
      {"id":"P4","tipo":"remedio","urgencia":3,"pessoas":2,"quantidade":2,"bairro":"Centro (fictício)","descricao":"entrega via posto de saúde"}],
     "ofertas":[
      {"id":"O1","tipo":"agua","quantidade":30,"bairro":"Centro (fictício)","voluntario":"Equipe Azul (fictícia)"},
      {"id":"O2","tipo":"alimento","quantidade":10,"bairro":"Alto da Serra (fictício)","voluntario":"Cozinha Solidária (fictícia)"},
      {"id":"O3","tipo":"abrigo","quantidade":5,"bairro":"Vila Rio (fictício)","voluntario":"Ginásio Municipal (fictício)"}]}"#).unwrap()
}

pub fn demo() -> String {
    let r = organizar(&demo_dados()).unwrap();
    let v = parse_json(&r).unwrap();
    let t = v.get("totais").cloned().unwrap_or(Json::Nulo);
    format!("ARA 286 · Crises & Solidariedade — demo (dados fictícios, offline)\n\
Pedidos: {} · ofertas: {} · unidades pedidas: {} · atendidas: {} · cobertura: {}% · pendentes: {}\n\
Prioridade: urgência maior primeiro; mesmo bairro atendido antes.\n\
Rotas fictícias de simulação (sem mapa real):\n{}\n\
Ressalva: em emergência real ligue 193 (Bombeiros), 192 (SAMU) ou 190 (Polícia).\n",
        t.num("pedidos", 0.0) as i64, t.num("ofertas", 0.0) as i64,
        t.num("unidades_pedidas", 0.0) as i64, t.num("unidades_atendidas", 0.0) as i64,
        t.num("cobertura_pct", 0.0) as i64, t.num("pendentes", 0.0) as i64,
        v.lista("rotas_ficticias").iter().map(|r| format!("  {} · {} → {} ({} un.)",
            r.txt("rota"), r.txt("de"), r.txt("para"), r.num("quantidade", 0.0) as i64)).collect::<Vec<_>>().join("\n"))
}

pub fn grafico_svg() -> String {
    let v = parse_json(&organizar(&demo_dados()).unwrap()).unwrap();
    let t = v.get("totais").cloned().unwrap_or(Json::Nulo);
    let itens = [("Unidades pedidas", t.num("unidades_pedidas", 0.0) as i64, "#f59e0b"),
                 ("Unidades atendidas", t.num("unidades_atendidas", 0.0) as i64, "#ef4444"),
                 ("Pedidos", t.num("pedidos", 0.0) as i64, "#fbbf24"),
                 ("Pendentes", t.num("pendentes", 0.0) as i64, "#f87171")];
    let mx = itens.iter().map(|i| i.1).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    for (i, (rot, val, cor)) in itens.iter().enumerate() {
        let y = 110 + i * 72; let larg = 520 * val / mx;
        barras += &format!("<text x=\"60\" y=\"{}\" fill=\"#e5e7eb\" font-size=\"20\" font-family=\"sans-serif\">{}</text><rect x=\"300\" y=\"{}\" width=\"{}\" height=\"34\" rx=\"17\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-size=\"20\" font-family=\"sans-serif\">{}</text>",
            y + 24, rot, y, larg, cor, 320 + larg, y + 24, val);
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"460\" viewBox=\"0 0 900 460\"><rect width=\"900\" height=\"460\" rx=\"28\" fill=\"#111114\"/><text x=\"60\" y=\"62\" fill=\"#f9fafb\" font-size=\"30\" font-family=\"sans-serif\">ARA 286 · Crises &amp; Solidariedade</text><text x=\"60\" y=\"90\" fill=\"#9ca3af\" font-size=\"17\" font-family=\"sans-serif\">pedidos × ofertas, rotas fictícias de simulação</text>{}</svg>\n", barras)
}

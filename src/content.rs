use serde::Serialize;

#[derive(Serialize)]
pub struct Tip {
    pub category: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub command: Option<&'static str>,
}

#[derive(Serialize)]
pub struct VersionInfo {
    pub platform: &'static str,
    pub version: &'static str,
    pub kind: &'static str,
    pub status: &'static str,
    pub description: &'static str,
    pub target: &'static str,
}

pub fn tips() -> Vec<Tip> {
    vec![
        Tip {
            category: "primeiros passos",
            title: "Comece pelo modo Normal",
            body: "É o ponto de partida mais equilibrado. Observe TPS e MSPT antes de trocar de perfil; não existe um modo universalmente mais rápido para toda hospedagem.",
            command: Some("/netherboost mode normal"),
        },
        Tip {
            category: "diagnóstico",
            title: "Compare períodos equivalentes",
            body: "Rode o benchmark em horários e condições parecidas. Mantenha o mesmo número de jogadores, mundo e atividade para que a comparação tenha utilidade.",
            command: Some("/netherboost benchmark"),
        },
        Tip {
            category: "chunks",
            title: "Não confunda pré-carregamento com geração",
            body: "O pré-carregamento deve ser limitado e adaptativo. Se CPU, RAM ou MSPT estiverem sob pressão, reduza operações auxiliares em vez de forçar mais chunks.",
            command: None,
        },
        Tip {
            category: "memória",
            title: "RAM livre não é o único indicador",
            body: "Acompanhe também pausas de GC, MSPT e crescimento ao longo de sessões longas. Apagar caches indiscriminadamente pode piorar o desempenho.",
            command: None,
        },
        Tip {
            category: "geyser",
            title: "Teste Java e Bedrock separadamente",
            body: "Faça uma rodada com jogadores Java e outra com Java + Bedrock. Isso ajuda a identificar diferenças de carga sem atribuir todo o custo ao Geyser ou ao Floodgate.",
            command: None,
        },
        Tip {
            category: "estabilidade",
            title: "Altere uma configuração por vez",
            body: "Guarde uma cópia do config.yml e mude apenas uma variável por teste. Assim fica mais fácil desfazer uma alteração que não ajudou.",
            command: Some("/netherboost status"),
        },
    ]
}

pub fn versions() -> Vec<VersionInfo> {
    vec![
        VersionInfo {
            platform: "Purpur",
            version: "1.1.1",
            kind: "Plugin Bukkit/Paper",
            status: "Prévia técnica",
            description: "Pacote com ajuste de metadados e descritor Bukkit tradicional para a linha Purpur.",
            target: "Purpur 26.3 · Java 25",
        },
        VersionInfo {
            platform: "Paper",
            version: "1.0.0",
            kind: "Plugin Bukkit/Paper",
            status: "Prévia técnica",
            description: "Edição preparada para Paper, com comandos e monitoramento da família de plugins.",
            target: "Paper 26.3 · Java 25",
        },
        VersionInfo {
            platform: "Fabric",
            version: "1.0.0",
            kind: "Mod server-side",
            status: "Prévia técnica",
            description: "Port da linha NetherBoost para o ciclo de vida e os eventos do Fabric.",
            target: "Minecraft 26.3 · Fabric · Java 25",
        },
    ]
}

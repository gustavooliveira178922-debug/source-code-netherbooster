const $ = (selector) => document.querySelector(selector);
const esc = (value = "") => String(value).replace(/[&<>"']/g, (char) => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[char]));
const fmtDate = (raw) => {
  if (!raw) return "DATA NÃO INFORMADA";
  const date = new Date(raw);
  return Number.isNaN(date.getTime()) ? "DATA NÃO INFORMADA" : new Intl.DateTimeFormat("pt-BR", { dateStyle: "medium" }).format(date);
};

let allTips = [];
let releaseData = null;

function renderReleaseFeed(feed) {
  releaseData = feed;
  const configured = Boolean(feed.repository_url || feed.source === "github");
  const connected = Boolean(feed.connected && feed.source === "github");
  const statusText = connected ? "GITHUB CONECTADO" : configured ? "GITHUB CONFIGURADO · SEM RESPOSTA" : "FEED NÃO CONFIGURADO";
  $("#feed-state-text").textContent = statusText;
  $("#feed-top-status").textContent = connected ? "CONECTADO" : configured ? "TENTANDO" : "LOCAL";
  $("#feed-source").textContent = connected ? "FONTE: GITHUB RELEASES" : "FONTE: AGUARDANDO GITHUB_REPOSITORY";
  $("#footer-feed").textContent = connected ? "FEED AO VIVO · GITHUB" : "FEED LOCAL · SEM REPOSITÓRIO";
  $("#feed-checked").textContent = feed.checked_at_unix
    ? `VERIFICADO ÀS ${new Date(feed.checked_at_unix * 1000).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })} · ATUALIZA A CADA 60S`
    : "CONSULTA AUTOMÁTICA · 60S";

  const list = $("#release-list");
  if (!feed.updates || feed.updates.length === 0) {
    list.innerHTML = feed.error
      ? `<div class="release-empty"><strong>Não foi possível carregar as Releases agora.</strong>${esc(feed.error)}</div>`
      : `<div class="release-empty"><strong>${connected ? "Nenhuma release publicada ainda." : configured ? "Repositório configurado; aguardando resposta." : "O feed está pronto para conectar."}</strong>${connected ? "Quando uma Release pública for criada no repositório, ela aparece aqui automaticamente." : configured ? "O site tentará consultar o GitHub novamente em até 60 segundos." : "Defina GITHUB_REPOSITORY=usuario/repositorio no ambiente do site para mostrar as Releases reais do projeto."}</div>`;
    return;
  }

  list.innerHTML = feed.updates.map((item) => `
    <article class="release-item">
      <div class="release-tag">${esc(item.tag)}</div>
      <div>
        <h3>${esc(item.title)}</h3>
        <p>${esc(item.body || "Sem descrição nesta release.")}</p>
      </div>
      <div class="release-meta">
        <span>${esc(fmtDate(item.published_at))}</span>
        ${item.prerelease ? '<span class="release-badge">PRÉ-RELEASE</span>' : '<span class="release-badge">RELEASE</span>'}
        <a href="${esc(item.url)}" target="_blank" rel="noopener noreferrer">ABRIR NOTAS ↗</a>
      </div>
    </article>`).join("");

  const repoUrl = feed.repository_url;
  if (repoUrl) {
    document.querySelectorAll(".version-link").forEach((link) => {
      const platform = link.dataset.platform;
      const matchingRelease = feed.updates.find((release) =>
        release.assets?.some((asset) => asset.name.toLowerCase().includes(platform) && asset.name.toLowerCase().endsWith(".jar"))
      );
      const matchingAsset = matchingRelease?.assets?.find((asset) => asset.name.toLowerCase().includes(platform) && asset.name.toLowerCase().endsWith(".jar"));
      const target = matchingAsset?.download_url || matchingRelease?.url || `${repoUrl}/releases`;
      let safeTarget = `${repoUrl}/releases`;
      try { if (new URL(target).protocol === "https:") safeTarget = target; } catch { /* keep safe GitHub releases URL */ }
      link.href = safeTarget;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      link.innerHTML = matchingAsset ? "BAIXAR JAR <span>↗</span>" : matchingRelease ? "ABRIR RELEASE <span>↗</span>" : "VER TODAS AS RELEASES <span>↗</span>";
    });
    $("#github-setup").classList.add("connected");
    $("#github-setup b").textContent = connected ? `Repositório conectado: ${repoUrl}` : `Repositório configurado: ${repoUrl}`;
    $("#github-setup p").textContent = connected ? "O histórico de versões está vindo das Releases públicas do GitHub. Publique uma nova Release para atualizar esta seção automaticamente." : "O repositório foi configurado, mas o feed está temporariamente indisponível. O site tentará consultar novamente.";
  }
}

async function loadFeed() {
  try {
    const response = await fetch("/api/updates", { cache: "no-store" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderReleaseFeed(await response.json());
  } catch (error) {
    $("#feed-state-text").textContent = "FEED INDISPONÍVEL";
    $("#feed-top-status").textContent = "OFFLINE";
    $("#release-list").innerHTML = '<div class="release-empty"><strong>Não foi possível consultar as atualizações.</strong>Confira se o servidor Rust está ativo e tente novamente.</div>';
  }
}

function renderTips(filter = "all") {
  const visible = allTips.filter((tip) => filter === "all" || tip.category === filter);
  $("#tips-list").innerHTML = visible.map((tip) => `
    <article class="tip-row">
      <div class="tip-category">${esc(tip.category)}</div>
      <div><h3>${esc(tip.title)}</h3><p>${esc(tip.body)}</p>${tip.command ? `<code class="tip-command">${esc(tip.command)}</code>` : ""}</div>
    </article>`).join("") || '<p class="tip-loading">Nenhuma dica nesta categoria ainda.</p>';
}

async function loadVersions() {
  try {
    const response = await fetch("/api/versions", { cache: "no-store" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const versions = await response.json();
    const classes = { Purpur: "purpur-icon", Paper: "paper-icon", Fabric: "fabric-icon" };
    $("#version-grid").innerHTML = versions.map((item) => `
      <article class="version-card ${item.platform === "Paper" ? "version-featured" : ""}">
        <div class="version-top"><span class="platform-icon ${classes[item.platform] || ""}">${esc(item.platform.slice(0, 1))}</span><span class="version-label">${esc(item.kind)}</span></div>
        <div class="platform-name">${esc(item.platform.toUpperCase())}</div>
        <div class="version-line"><strong>${esc(item.version)}</strong><span>${esc(item.status.toUpperCase())}</span></div>
        <p>${esc(item.description)}<br><small>${esc(item.target)}</small></p>
        <a class="version-link" data-platform="${esc(item.platform.toLowerCase())}" href="#github-setup">VER RELEASE <span>↗</span></a>
      </article>`).join("");
    if (releaseData) renderReleaseFeed(releaseData);
  } catch {
    // Os cards estáticos no HTML permanecem como fallback.
  }
}

async function loadTips() {
  try {
    const response = await fetch("/api/tips", { cache: "no-store" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    allTips = await response.json();
    renderTips();
  } catch {
    $("#tips-list").innerHTML = '<p class="tip-loading">Não foi possível carregar as dicas. Atualize a página para tentar novamente.</p>';
  }
}

$("#tips-filter").addEventListener("click", (event) => {
  const button = event.target.closest("button[data-filter]");
  if (!button) return;
  document.querySelectorAll("#tips-filter button").forEach((item) => item.classList.toggle("active", item === button));
  renderTips(button.dataset.filter);
});

$("#menu-toggle").addEventListener("click", () => $(".main-nav").classList.toggle("open"));
document.querySelectorAll(".main-nav a").forEach((link) => link.addEventListener("click", () => $(".main-nav").classList.remove("open")));
$("#year").textContent = new Date().getFullYear();
loadFeed();
loadVersions();
loadTips();
setInterval(loadFeed, 60_000);

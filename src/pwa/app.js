const els = {
  blocked: document.getElementById("blocked"),
  ready: document.getElementById("ready"),
  working: document.getElementById("working"),
  nBlocked: document.getElementById("n-blocked"),
  nReady: document.getElementById("n-ready"),
  nWorking: document.getElementById("n-working"),
  live: document.getElementById("live"),
};

function setLive(on) {
  els.live.textContent = on ? "live" : "offline";
  els.live.classList.toggle("on", on);
}

function cardBlocked(wt) {
  const wrap = document.createElement("article");
  wrap.className = "card blocked";
  wrap.innerHTML = `
    <div class="row">
      <div class="task">🟡 ${escapeHtml(wt.task)}</div>
      <span class="badge">${escapeHtml(wt.agent || "")}</span>
    </div>
    <div class="meta">lane ${escapeHtml(wt.lane || "—")} · ${escapeHtml(wt.age || "")}</div>
    <p class="summary">${escapeHtml(wt.summary || "Needs a reply")}</p>
    <form class="reply">
      <input name="message" type="text" enterkeyhint="send" autocomplete="off"
        placeholder="Reply — voice dictation works" />
      <button type="submit">Send</button>
    </form>
  `;
  wrap.querySelector("form").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const input = wrap.querySelector("input");
    const message = input.value.trim();
    if (!message) return;
    input.disabled = true;
    try {
      const res = await fetch(`/api/reply/${encodeURIComponent(wt.task)}`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ message }),
      });
      if (!res.ok) throw new Error("reply failed");
      input.value = "";
    } catch (err) {
      alert("Could not send. Is the tmux session still running?");
    } finally {
      input.disabled = false;
    }
  });
  return wrap;
}

function cardReady(wt) {
  const wrap = document.createElement("article");
  wrap.className = "card";
  const preview = wt.preview_url
    ? `<a class="preview" href="${escapeAttr(wt.preview_url)}" target="_blank" rel="noopener">Preview</a>`
    : `<div class="meta">No preview URL yet</div>`;
  wrap.innerHTML = `
    <div class="row">
      <div class="task">🟢 ${escapeHtml(wt.task)}</div>
      <span class="badge">${escapeHtml(wt.agent || "")}</span>
    </div>
    <div class="meta">lane ${escapeHtml(wt.lane || "—")} · ${escapeHtml(wt.age || "")}</div>
    <p class="summary">${escapeHtml(wt.summary || "Ready")}</p>
    ${preview}
  `;
  return wrap;
}

function cardWorking(wt) {
  const wrap = document.createElement("article");
  wrap.className = "card";
  wrap.innerHTML = `
    <div class="row">
      <div class="task">⚙️ ${escapeHtml(wt.task)}</div>
      <span class="meta">${escapeHtml(wt.agent || "")} · ${escapeHtml(wt.age || "")}</span>
    </div>
    <div class="meta">${escapeHtml(wt.summary || "Working")}</div>
  `;
  return wrap;
}

function render(report) {
  const list = report.worktrees || [];
  const blocked = list.filter((w) => w.state === "blocked");
  const ready = list.filter((w) => w.state === "ready");
  const working = list.filter((w) => w.state === "working");
  els.nBlocked.textContent = String(report.counts?.blocked ?? blocked.length);
  els.nReady.textContent = String(report.counts?.ready ?? ready.length);
  els.nWorking.textContent = String(report.counts?.working ?? working.length);
  fill(els.blocked, blocked, cardBlocked, "Nothing needs you.");
  fill(els.ready, ready, cardReady, "No previews waiting.");
  fill(els.working, working, cardWorking, "No agents working.");
}

function fill(root, items, make, empty) {
  root.replaceChildren();
  if (!items.length) {
    const p = document.createElement("div");
    p.className = "empty";
    p.textContent = empty;
    root.append(p);
    return;
  }
  for (const item of items) root.append(make(item));
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}
function escapeAttr(value) {
  return escapeHtml(value).replaceAll("'", "&#39;");
}

async function refresh() {
  const res = await fetch("/api/status");
  if (!res.ok) throw new Error("status failed");
  render(await res.json());
}

function connect() {
  const es = new EventSource("/api/events");
  es.addEventListener("status", (ev) => {
    setLive(true);
    try { render(JSON.parse(ev.data)); } catch (_) {}
  });
  es.onopen = () => setLive(true);
  es.onerror = () => {
    setLive(false);
    es.close();
    setTimeout(connect, 1500);
  };
}

refresh().catch(() => setLive(false));
connect();
if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js").catch(() => {});
}

const { invoke } = window.__TAURI__.core;

const state = { data: { profile: null, weights: [], workouts: [], updated_at: 0 }, report: null, stats: null, sync: null };

const $ = (sel) => document.querySelector(sel);
const fmt = (n, d = 1) => Number(n).toLocaleString("fr-FR", { maximumFractionDigits: d, minimumFractionDigits: d });
const fmt0 = (n) => Number(n).toLocaleString("fr-FR", { maximumFractionDigits: 0 });
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
// Date locale (et non UTC : à 0 h 30 en France, toISOString donnerait la veille).
const isoLocal = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const today = () => isoLocal(new Date());
const frDate = (iso) => new Date(iso + "T12:00:00").toLocaleDateString("fr-FR", { day: "numeric", month: "short", year: "numeric" });

// ---------- Navigation ----------
function showView(name) {
  document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${name}`));
  document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.view === name));
  window.scrollTo(0, 0);
  // Les graphiques se dessinent avec une petite animation à chaque ouverture de l'onglet.
  if (name === "stats") renderStats(true);
}
document.querySelectorAll(".nav-btn").forEach((b) => b.addEventListener("click", () => showView(b.dataset.view)));

// ---------- Profil ----------
const form = $("#profile-form");
const NUMERIC = ["age", "height_cm", "weight_kg", "days_per_week", "session_minutes"];
const OPTIONAL_NUMERIC = ["waist_cm", "target_weight_kg"];

function readProfile() {
  const fd = new FormData(form);
  const p = {
    name: (fd.get("name") || "").trim(),
    sex: fd.get("sex"),
    activity: fd.get("activity"),
    goal: fd.get("goal"),
    level: fd.get("level"),
    equipment: fd.get("equipment"),
    health_flags: fd.getAll("health_flags"),
  };
  for (const k of NUMERIC) p[k] = Number(fd.get(k));
  for (const k of OPTIONAL_NUMERIC) p[k] = fd.get(k) === "" ? null : Number(fd.get(k));
  return p;
}

function fillProfile(p) {
  for (const [k, v] of Object.entries(p)) {
    const el = form.elements[k];
    if (!el || k === "health_flags") continue;
    if (el instanceof RadioNodeList) {
      [...el].forEach((r) => (r.checked = r.value === v));
    } else {
      el.value = v ?? "";
    }
  }
  form.querySelectorAll('input[name="health_flags"]').forEach((c) => (c.checked = p.health_flags?.includes(c.value)));
}

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  $("#form-error").textContent = "";
  try {
    const profile = readProfile();
    state.data = await invoke("save_profile", { profile });
    await refreshReport();
    renderWeights();
    await refreshStats();
    showView("report");
  } catch (err) {
    $("#form-error").textContent = err;
  }
});

// ---------- Rapport ----------
async function refreshReport() {
  if (!state.data.profile) return;
  state.report = await invoke("generate_report", { profile: state.data.profile });
  renderReport();
  renderServices();
  populatePlanSelect();
  renderNextSession();
}

function kpi(label, value, sub = "", extra = "") {
  return `<div class="kpi"><div class="label">${label}</div><div class="value">${value}</div>${extra}<div class="sub">${sub}</div></div>`;
}

function renderReport() {
  const r = state.report;
  const p = state.data.profile;
  const m = r.metrics;
  $("#print-btn").hidden = false;
  $("#report-subtitle").textContent = `${p.name ? p.name + " — " : ""}rapport généré le ${new Date().toLocaleDateString("fr-FR")}`;

  // Position du marqueur d'IMC sur une échelle 15 → 40.
  const bmiPos = Math.min(100, Math.max(0, ((m.bmi - 15) / 25) * 100));
  let weightChange = "";
  if (m.weekly_change_kg_min != null) {
    weightChange = kpi(
      "Rythme conseillé",
      `${m.weekly_change_kg_min > 0 ? "+" : ""}${fmt(m.weekly_change_kg_min)} à ${m.weekly_change_kg_max > 0 ? "+" : ""}${fmt(m.weekly_change_kg_max)} <small>kg/sem</small>`,
      m.weeks_to_target_min != null
        ? `Objectif de ${fmt(p.target_weight_kg)} kg atteint en ~${m.weeks_to_target_min} à ${m.weeks_to_target_max} semaines`
        : "Renseigne un poids cible pour une estimation de durée"
    );
  }
  const waist = m.waist_to_height != null
    ? kpi("Tour de taille / taille", fmt(m.waist_to_height, 2), esc(m.waist_note), `<span class="badge ${m.waist_level}">${m.waist_level === "ok" ? "Sain" : m.waist_level === "warn" ? "À surveiller" : "Élevé"}</span>`)
    : "";

  $("#report").innerHTML = `
    <div class="alerts">${r.alerts.map((a) => `<div class="alert ${a.level}">${esc(a.text)}</div>`).join("")}</div>

    <div class="kpis">
      ${kpi("IMC", fmt(m.bmi), `Poids santé pour ta taille : ${fmt(m.healthy_weight_min)}–${fmt(m.healthy_weight_max)} kg`,
        `<span class="badge ${m.bmi_level}">${esc(m.bmi_label)}</span><div class="bmi-bar"><div class="marker" style="left:${bmiPos}%"></div></div>`)}
      ${kpi("Calories / jour", `${fmt0(m.target_kcal)} <small>kcal</small>`, esc(m.kcal_note))}
      ${kpi("Protéines / jour", `${fmt0(m.protein_g_min)}–${fmt0(m.protein_g_max)} <small>g</small>`, esc(m.protein_note))}
      ${kpi("Dépense estimée", `${fmt0(m.tdee_kcal)} <small>kcal</small>`, `Métabolisme de base : ${fmt0(m.bmr_kcal)} kcal (Mifflin-St Jeor)`)}
      ${kpi("Hydratation", `~${fmt(m.water_l)} <small>L/jour</small>`, "Eau des boissons + aliments. Ajoute 0,5–1 L par heure d'effort.")}
      ${kpi("Fréquence cardiaque", `${m.max_hr} <small>bpm max</small>`, `Zone 2 (endurance fondamentale) : ${m.zone2_min}–${m.zone2_max} bpm`)}
      ${weightChange}
      ${waist}
    </div>

    <h2 class="section-title">Ton programme d'entraînement</h2>
    <div class="card plan-summary">
      <p><b>${esc(r.plan.summary)}</b></p>
      <p>${esc(r.plan.weekly_cardio_target)}</p>
      <p class="muted">${esc(r.plan.intensity_guide)}</p>
    </div>
    <div class="week" style="margin-top:14px">
      ${r.plan.sessions.map(renderSession).join("")}
    </div>

    <h2 class="section-title">Progression & récupération</h2>
    <div class="card"><ul class="tips">${r.plan.progression.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></div>

    <h2 class="section-title">Sources scientifiques</h2>
    <div class="card sources">${r.sources.map((s) => `<div><b>${esc(s.label)}</b> — ${esc(s.detail)}</div>`).join("")}</div>
  `;
}

function renderSession(s) {
  return `
    <div class="session ${s.kind}">
      <div class="day">${esc(s.day)}</div>
      <h3>${esc(s.title)}</h3>
      <div class="meta">⏱ ~${s.duration_min} min</div>
      <div class="step">🔸 <b>Échauffement :</b> ${esc(s.warmup)}</div>
      ${s.exercises.map((e) => `
        <div class="ex">
          <div class="name">${esc(e.name)}</div>
          <div class="dose"><span>${esc(e.sets)} × ${esc(e.reps)}</span>${e.rest !== "—" ? `<span>repos ${esc(e.rest)}</span>` : ""}</div>
          <div class="note">${esc(e.notes)}</div>
          ${howTo(e)}
        </div>`).join("")}
      <div class="step">🔹 <b>Retour au calme :</b> ${esc(s.cooldown)}</div>
    </div>`;
}

function howTo(e) {
  return `<details class="howto"><summary>Comment faire ? <span class="muscle-tag">${esc(e.muscle)}</span></summary><p>${esc(e.how_to)}</p></details>`;
}

$("#print-btn").addEventListener("click", () => {
  // Ouvre toutes les explications pour l'impression.
  document.querySelectorAll("#report details").forEach((d) => (d.open = true));
  window.print();
});

// ---------- Services ----------
function renderServices() {
  const services = state.report?.services;
  if (!services) {
    $("#services").innerHTML = `<div class="card muted">Complète ton profil pour voir les services adaptés.</div>`;
    return;
  }
  const groups = {};
  for (const s of services) (groups[s.category] ||= []).push(s);
  $("#services").innerHTML = Object.entries(groups).map(([cat, list]) => `
    <div class="service-group">
      <h2>${esc(cat)}</h2>
      <div class="services-grid">
        ${list.map((s) => `
          <div class="service ${s.recommended_because ? "recommended" : ""}">
            <div class="name">${s.recommended_because ? "⭐ " : ""}${esc(s.name)}</div>
            <div class="desc">${esc(s.description)}</div>
            ${s.recommended_because ? `<div class="why">${esc(s.recommended_because)}</div>` : ""}
            <div class="footer">
              ${s.phone ? `<span class="phone">📞 ${esc(s.phone)}</span>` : ""}
              ${s.url ? `<button class="link" data-url="${esc(s.url)}">Ouvrir le site ↗</button>` : ""}
            </div>
          </div>`).join("")}
      </div>
    </div>`).join("");
}

$("#services").addEventListener("click", async (e) => {
  const url = e.target.closest("[data-url]")?.dataset.url;
  if (url) {
    try { await invoke("open_link", { url }); } catch (err) { alert(err); }
  }
});

// ---------- Suivi du poids ----------
const weightForm = $("#weight-form");
weightForm.elements.date.value = today();
weightForm.elements.date.max = today();

weightForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  $("#weight-error").textContent = "";
  try {
    state.data = await invoke("add_weight", {
      date: weightForm.elements.date.value,
      weightKg: Number(weightForm.elements.weight_kg.value),
    });
    weightForm.elements.weight_kg.value = "";
    afterWeightChange();
  } catch (err) {
    $("#weight-error").textContent = err;
  }
});

$("#weight-table").addEventListener("click", async (e) => {
  const date = e.target.closest("[data-delete]")?.dataset.delete;
  if (!date || !confirm(`Supprimer la pesée du ${frDate(date)} ?`)) return;
  state.data = await invoke("delete_weight", { date });
  afterWeightChange();
});

async function afterWeightChange() {
  renderWeights();
  await refreshStats();
  if (state.data.profile) {
    form.elements.weight_kg.value = state.data.profile.weight_kg;
    await refreshReport();
  }
}

function renderWeights() {
  const w = state.data.weights;
  const p = state.data.profile;

  if (w.length === 0) {
    $("#weight-stats").innerHTML = "";
    $("#weight-chart").innerHTML = `<div class="empty">Aucune pesée pour l'instant. Ajoute ta première mesure ci-dessus.</div>`;
    $("#weight-table").innerHTML = "";
    return;
  }

  const first = w[0], last = w[w.length - 1];
  const diff = last.weight_kg - first.weight_kg;
  const days = (new Date(last.date) - new Date(first.date)) / 86400000;
  const perWeek = days >= 7 ? (diff / days) * 7 : null;
  const stat = (label, value) => `<div class="stat"><div class="label">${label}</div><div class="value">${value}</div></div>`;
  $("#weight-stats").innerHTML = [
    stat("Départ", `${fmt(first.weight_kg)} kg`),
    stat("Actuel", `${fmt(last.weight_kg)} kg`),
    stat("Évolution", `${diff > 0 ? "+" : ""}${fmt(diff)} kg`),
    perWeek != null ? stat("Moyenne / semaine", `${perWeek > 0 ? "+" : ""}${fmt(perWeek, 2)} kg`) : "",
    p ? stat("IMC actuel", fmt(last.weight_kg / (p.height_cm / 100) ** 2)) : "",
    p?.target_weight_kg ? stat("Reste à faire", `${fmt(Math.abs(p.target_weight_kg - last.weight_kg))} kg`) : "",
  ].join("");

  $("#weight-chart").innerHTML = chartSvg(w, p);

  $("#weight-table").innerHTML = `
    <tr><th>Date</th><th>Poids</th><th>Écart</th><th></th></tr>
    ${[...w].reverse().map((e, i, arr) => {
      const prev = arr[i + 1];
      const d = prev ? e.weight_kg - prev.weight_kg : null;
      return `<tr><td>${frDate(e.date)}</td><td>${fmt(e.weight_kg)} kg</td>
        <td>${d == null ? "—" : `${d > 0 ? "+" : ""}${fmt(d)} kg`}</td>
        <td style="text-align:right"><button class="link" data-delete="${e.date}">Supprimer</button></td></tr>`;
    }).join("")}`;
}

function chartSvg(w, p) {
  const W = 900, H = 280, pad = { l: 48, r: 16, t: 16, b: 30 };
  const values = w.map((e) => e.weight_kg);
  const healthy = p ? [18.5 * (p.height_cm / 100) ** 2, 24.9 * (p.height_cm / 100) ** 2] : null;
  const target = p?.target_weight_kg;
  const all = [...values, ...(target ? [target] : [])];
  let lo = Math.min(...all) - 1.5, hi = Math.max(...all) + 1.5;
  if (hi - lo < 4) { const mid = (hi + lo) / 2; lo = mid - 2; hi = mid + 2; }

  const t0 = new Date(w[0].date).getTime();
  const t1 = new Date(w[w.length - 1].date).getTime();
  const x = (d) => pad.l + (t1 === t0 ? (W - pad.l - pad.r) / 2 : ((new Date(d).getTime() - t0) / (t1 - t0)) * (W - pad.l - pad.r));
  const y = (v) => pad.t + (1 - (v - lo) / (hi - lo)) * (H - pad.t - pad.b);

  const ticks = [];
  const step = (hi - lo) > 20 ? 5 : (hi - lo) > 8 ? 2 : 1;
  for (let v = Math.ceil(lo / step) * step; v <= hi; v += step) ticks.push(v);

  let band = "";
  if (healthy) {
    const top = Math.min(hi, healthy[1]), bottom = Math.max(lo, healthy[0]);
    if (top > bottom) band = `<rect x="${pad.l}" y="${y(top)}" width="${W - pad.l - pad.r}" height="${y(bottom) - y(top)}" fill="#10b981" opacity="0.08"/>`;
  }
  const targetLine = target
    ? `<line x1="${pad.l}" x2="${W - pad.r}" y1="${y(target)}" y2="${y(target)}" stroke="#2563eb" stroke-dasharray="6 5"/>
       <text x="${W - pad.r}" y="${y(target) - 6}" text-anchor="end" font-size="12" fill="#2563eb">Objectif ${fmt(target)} kg</text>`
    : "";
  const path = w.map((e, i) => `${i ? "L" : "M"}${x(e.date)},${y(e.weight_kg)}`).join(" ");

  return `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Évolution du poids">
    ${band}
    ${ticks.map((v) => `<line x1="${pad.l}" x2="${W - pad.r}" y1="${y(v)}" y2="${y(v)}" stroke="currentColor" opacity="0.08"/>
      <text x="${pad.l - 8}" y="${y(v) + 4}" text-anchor="end" font-size="12" fill="currentColor" opacity="0.6">${v}</text>`).join("")}
    ${targetLine}
    <path d="${path}" fill="none" stroke="#10b981" stroke-width="2.5" stroke-linejoin="round"/>
    ${w.map((e) => `<circle cx="${x(e.date)}" cy="${y(e.weight_kg)}" r="4" fill="#10b981"><title>${frDate(e.date)} : ${fmt(e.weight_kg)} kg</title></circle>`).join("")}
    <text x="${pad.l}" y="${H - 8}" font-size="12" fill="currentColor" opacity="0.6">${frDate(w[0].date)}</text>
    <text x="${W - pad.r}" y="${H - 8}" text-anchor="end" font-size="12" fill="currentColor" opacity="0.6">${frDate(w[w.length - 1].date)}</text>
  </svg>`;
}


// =====================================================================
// Outils communs
// =====================================================================
const uid = () => (window.crypto?.randomUUID ? crypto.randomUUID() : Date.now().toString(36) + Math.random().toString(36).slice(2, 10));
const reduceMotion = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;
const KIND_LABEL = { strength: "Musculation", cardio: "Cardio", mobility: "Mobilité" };
const MUSCLES = ["Pectoraux", "Dos", "Épaules", "Bras", "Jambes", "Fessiers", "Abdos & gainage", "Cardio"];
const WEEKDAYS = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];
const fmtMin = (m) => (m >= 60 ? `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}` : `${m} min`);
const shortDate = (iso) => new Date(iso + "T12:00:00").toLocaleDateString("fr-FR", { day: "2-digit", month: "2-digit" });
const firstInt = (s) => parseInt(String(s).match(/\d+/)?.[0] ?? "", 10) || 0;
const plural = (n, word) => `${n} ${word}${n > 1 ? "s" : ""}`;

function toast(html) {
  const el = document.createElement("div");
  el.className = "toast";
  el.innerHTML = html;
  $("#toasts").append(el);
  setTimeout(() => el.classList.add("out"), 3200);
  setTimeout(() => el.remove(), 3700);
}

function showError(err) {
  toast(`<span class="error-text">⚠️ ${esc(err)}</span>`);
}

// Infobulle partagée par tous les graphiques : tout élément [data-tip] en affiche une.
const tooltip = $("#tooltip");
document.addEventListener("mouseover", (e) => {
  const t = e.target.closest("[data-tip]");
  if (!t) return (tooltip.hidden = true);
  tooltip.innerHTML = t.dataset.tip;
  tooltip.hidden = false;
});
document.addEventListener("mousemove", (e) => {
  if (tooltip.hidden) return;
  const r = tooltip.getBoundingClientRect();
  const x = Math.min(e.clientX + 14, window.innerWidth - r.width - 8);
  const y = e.clientY - r.height - 12 < 0 ? e.clientY + 16 : e.clientY - r.height - 12;
  tooltip.style.transform = `translate(${x}px, ${y}px)`;
});

// =====================================================================
// Journal de séances
// =====================================================================
const wForm = $("#workout-form");
let editingId = null;

const planSessions = () => state.report?.plan?.sessions ?? [];

/** Nom d'exercice → groupe musculaire (programme + historique), pour pré-remplir. */
function knownMuscles() {
  const map = new Map();
  for (const w of state.data.workouts) for (const e of w.exercises) map.set(e.name.toLowerCase(), e.muscle);
  for (const s of planSessions()) for (const e of s.exercises) map.set(e.name.toLowerCase(), e.muscle);
  return map;
}

function populatePlanSelect() {
  $("#from-plan").innerHTML =
    `<option value="">— séance libre —</option>` +
    planSessions().map((s, i) => `<option value="${i}">${esc(s.day)} · ${esc(s.title)}</option>`).join("");
  const names = new Set();
  for (const s of planSessions()) for (const e of s.exercises) if (e.muscle !== "Cardio") names.add(e.name);
  for (const w of state.data.workouts) for (const e of w.exercises) names.add(e.name);
  $("#exercise-names").innerHTML = [...names].sort().map((n) => `<option value="${esc(n)}"></option>`).join("");
}

function exerciseRow(e = {}) {
  const muscle = e.muscle ?? "Jambes";
  return `<div class="ex-row">
    <input class="ex-name" list="exercise-names" placeholder="Nom de l'exercice" value="${esc(e.name ?? "")}" maxlength="80" />
    <select class="ex-muscle" aria-label="Groupe musculaire">${MUSCLES.map((m) => `<option ${m === muscle ? "selected" : ""}>${m}</option>`).join("")}</select>
    <label class="mini">Séries<input class="ex-sets" type="number" min="0" max="50" value="${e.sets ?? 3}" /></label>
    <label class="mini">Reps<input class="ex-reps" type="number" min="0" max="1000" value="${e.reps ?? 10}" /></label>
    <label class="mini">kg<input class="ex-kg" type="number" min="0" max="1000" step="0.5" value="${e.weight_kg ?? ""}" placeholder="—" /></label>
    <button type="button" class="icon-btn ex-remove" title="Retirer cet exercice" aria-label="Retirer">✕</button>
  </div>`;
}

function setRows(list) {
  $("#exercise-rows").innerHTML = list.map(exerciseRow).join("");
}

function applyPlanSession(i) {
  const s = planSessions()[i];
  if (!s) return;
  const f = wForm.elements;
  f.title.value = s.title;
  f.kind.value = s.kind;
  f.duration_min.value = s.duration_min;
  setRows(
    s.kind === "cardio"
      ? []
      : s.exercises.map((e) => ({ name: e.name, muscle: e.muscle, sets: firstInt(e.sets) || 3, reps: firstInt(e.reps) || 10 }))
  );
}

function openWorkoutForm(workout = null, planIndex = null) {
  editingId = workout?.id ?? null;
  $("#workout-error").textContent = "";
  $("#workout-form-title").textContent = workout ? "Modifier la séance" : "Nouvelle séance";
  const f = wForm.elements;
  f.date.max = today();
  f.date.value = workout?.date ?? today();
  f.title.value = workout?.title ?? "";
  f.kind.value = workout?.kind ?? "strength";
  f.duration_min.value = workout?.duration_min ?? state.data.profile?.session_minutes ?? 45;
  f.distance_km.value = workout?.distance_km ?? "";
  f.rpe.value = workout?.rpe ?? 6;
  $("#rpe-value").textContent = f.rpe.value;
  f.notes.value = workout?.notes ?? "";
  $("#from-plan").value = "";
  setRows(workout ? workout.exercises : [{}]);
  if (planIndex != null) {
    $("#from-plan").value = String(planIndex);
    applyPlanSession(planIndex);
  }
  wForm.hidden = false;
  wForm.scrollIntoView({ behavior: reduceMotion() ? "auto" : "smooth", block: "start" });
}

function readWorkout() {
  const f = wForm.elements;
  const num = (v) => (v === "" ? null : Number(v));
  const existing = state.data.workouts.find((w) => w.id === editingId);
  return {
    id: editingId ?? uid(),
    date: f.date.value,
    title: f.title.value.trim(),
    kind: f.kind.value,
    duration_min: Number(f.duration_min.value),
    rpe: Number(f.rpe.value),
    distance_km: num(f.distance_km.value),
    notes: f.notes.value.trim(),
    updated_at: existing?.updated_at ?? 0,
    exercises: [...document.querySelectorAll("#exercise-rows .ex-row")]
      .map((r) => ({
        name: r.querySelector(".ex-name").value.trim(),
        muscle: r.querySelector(".ex-muscle").value,
        sets: Number(r.querySelector(".ex-sets").value) || 0,
        reps: Number(r.querySelector(".ex-reps").value) || 0,
        weight_kg: num(r.querySelector(".ex-kg").value),
      }))
      .filter((e) => e.name),
  };
}

$("#new-workout-btn").addEventListener("click", () => openWorkoutForm());
$("#cancel-workout").addEventListener("click", () => { wForm.hidden = true; editingId = null; });
$("#add-exercise").addEventListener("click", () => {
  $("#exercise-rows").insertAdjacentHTML("beforeend", exerciseRow());
  $("#exercise-rows .ex-row:last-child .ex-name").focus();
});
$("#exercise-rows").addEventListener("click", (e) => e.target.closest(".ex-remove")?.closest(".ex-row").remove());
$("#exercise-rows").addEventListener("change", (e) => {
  if (!e.target.classList.contains("ex-name")) return;
  const muscle = knownMuscles().get(e.target.value.trim().toLowerCase());
  if (muscle) e.target.closest(".ex-row").querySelector(".ex-muscle").value = muscle;
});
$("#from-plan").addEventListener("change", (e) => e.target.value !== "" && applyPlanSession(Number(e.target.value)));
wForm.elements.rpe.addEventListener("input", (e) => ($("#rpe-value").textContent = e.target.value));

wForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  $("#workout-error").textContent = "";
  const isNew = editingId == null;
  const before = state.stats;
  try {
    state.data = await invoke("save_workout", { workout: readWorkout() });
    wForm.hidden = true;
    editingId = null;
    renderWorkouts();
    await refreshStats();
    if (isNew) celebrate(before, state.stats);
  } catch (err) {
    $("#workout-error").textContent = err;
  }
});

$("#workout-list").addEventListener("click", async (e) => {
  const edit = e.target.closest("[data-edit]")?.dataset.edit;
  const del = e.target.closest("[data-delete-workout]")?.dataset.deleteWorkout;
  if (edit) openWorkoutForm(state.data.workouts.find((w) => w.id === edit));
  if (del) {
    const w = state.data.workouts.find((x) => x.id === del);
    if (!w || !confirm(`Supprimer la séance « ${w.title} » du ${frDate(w.date)} ?`)) return;
    try {
      state.data = await invoke("delete_workout", { id: del });
      renderWorkouts();
      await refreshStats();
    } catch (err) { showError(err); }
  }
});

$("#next-session").addEventListener("click", (e) => {
  const i = e.target.closest("[data-start]")?.dataset.start;
  if (i != null) openWorkoutForm(null, Number(i));
});

/** Petite récompense discrète après une nouvelle séance. */
function celebrate(before, after) {
  if (!before || !after) return;
  const gained = after.game.xp - before.game.xp;
  if (gained > 0) toast(`<b>+${gained} XP</b> · séance enregistrée`);
  if (after.game.level > before.game.level) toast(`🎉 <b>Niveau ${after.game.level}</b> atteint`);
  const had = new Set(before.game.badges.filter((b) => b.earned).map((b) => b.id));
  for (const b of after.game.badges) if (b.earned && !had.has(b.id)) toast(`${b.icon} Badge débloqué : <b>${esc(b.label)}</b>`);
}

function renderWorkouts() {
  const list = [...state.data.workouts].reverse();
  if (!list.length) {
    $("#workout-list").innerHTML = `<div class="card empty">Aucune séance enregistrée. Clique sur <b>+ Nouvelle séance</b> ou démarre la séance suggérée ci-dessus.</div>`;
    return;
  }
  const months = {};
  for (const w of list) {
    const m = new Date(w.date + "T12:00:00").toLocaleDateString("fr-FR", { month: "long", year: "numeric" });
    (months[m] ||= []).push(w);
  }
  $("#workout-list").innerHTML = Object.entries(months).map(([month, ws]) => `
    <h2 class="section-title month">${esc(month)} <small>${plural(ws.length, "séance")} · ${fmtMin(ws.reduce((a, w) => a + w.duration_min, 0))}</small></h2>
    <div class="workout-items">
      ${ws.map((w) => `
        <details class="workout-item ${w.kind}">
          <summary>
            <span class="w-date">${frDate(w.date)}</span>
            <span class="w-title">${esc(w.title)}</span>
            <span class="kind-chip ${w.kind}">${KIND_LABEL[w.kind]}</span>
            <span class="w-meta">⏱ ${fmtMin(w.duration_min)}${w.distance_km ? ` · ${fmt(w.distance_km)} km` : ""} · effort ${w.rpe}/10${w.exercises.length ? ` · ${plural(w.exercises.length, "exercice")}` : ""}</span>
          </summary>
          ${w.exercises.length ? `<table class="ex-table"><tr><th>Exercice</th><th>Muscle</th><th>Séries × reps</th><th>Charge</th></tr>
            ${w.exercises.map((e) => `<tr><td>${esc(e.name)}</td><td>${esc(e.muscle)}</td><td>${e.sets} × ${e.reps}</td><td>${e.weight_kg ? fmt(e.weight_kg) + " kg" : "—"}</td></tr>`).join("")}
          </table>` : ""}
          ${w.notes ? `<p class="w-notes">${esc(w.notes)}</p>` : ""}
          <div class="w-actions">
            <button class="link" data-edit="${esc(w.id)}">Modifier</button>
            <button class="link danger-link" data-delete-workout="${esc(w.id)}">Supprimer</button>
          </div>
        </details>`).join("")}
    </div>`).join("");
}

/** Séance suggérée : la prochaine du programme non encore faite cette semaine. */
function renderNextSession() {
  const plan = planSessions();
  if (!plan.length) {
    $("#next-session").innerHTML = `<div class="card muted">Complète ton profil pour recevoir un programme et des séances suggérées.</div>`;
    return;
  }
  const done = state.stats?.game.week_sessions ?? 0;
  const i = done % plan.length;
  const s = plan[i];
  const goalReached = done >= plan.length;
  const least = state.stats?.least_trained;
  $("#next-session").innerHTML = `
    <div class="card next-card ${s.kind}">
      <div class="row">
        <div>
          <div class="eyebrow">${goalReached ? "Objectif de la semaine atteint 🎉 · séance bonus" : `Séance suggérée · ${done}/${plan.length} cette semaine`}</div>
          <h2>${esc(s.title)} <small class="muted">~${s.duration_min} min</small></h2>
        </div>
        <button class="primary" data-start="${i}">Commencer cette séance</button>
      </div>
      <div class="next-exercises">
        ${s.exercises.map((e) => `
          <div class="ex">
            <div class="name">${esc(e.name)}</div>
            <div class="dose"><span>${esc(e.sets)} × ${esc(e.reps)}</span>${e.rest !== "—" ? `<span>repos ${esc(e.rest)}</span>` : ""}</div>
            ${howTo(e)}
          </div>`).join("")}
      </div>
      ${least ? `<p class="hint">💡 Ces 4 dernières semaines, le groupe musculaire le moins travaillé est <b>${esc(least)}</b>.</p>` : ""}
    </div>`;
}

// =====================================================================
// Statistiques & graphiques (SVG faits main, sans dépendance)
// =====================================================================
async function refreshStats() {
  state.stats = await invoke("get_stats", { today: today() });
  renderXpMini();
  renderNextSession();
  if ($("#view-stats").classList.contains("active")) renderStats(false);
}

function renderXpMini() {
  const g = state.stats?.game;
  const el = $("#xp-mini");
  if (!g || (g.xp === 0 && !state.data.workouts.length)) return (el.hidden = true);
  const pct = ((g.xp - g.level_floor) / (g.level_ceil - g.level_floor)) * 100;
  el.hidden = false;
  el.innerHTML = `<div class="xp-line"><b>Niveau ${g.level}</b><span>${fmt0(g.xp)} XP</span></div>
    <div class="xp-bar" title="${fmt0(g.level_ceil - g.xp)} XP avant le niveau ${g.level + 1}"><span style="width:${pct}%"></span></div>
    ${g.streak_weeks > 1 ? `<div class="xp-streak">🔥 ${g.streak_weeks} semaines d'affilée</div>` : ""}`;
}

function niceMax(v) {
  if (v <= 0) return 1;
  const p = 10 ** Math.floor(Math.log10(v));
  return [1, 2, 2.5, 5, 10].map((m) => m * p).find((m) => m >= v);
}

function radarSvg(axes) {
  const cx = 160, cy = 150, R = 105, n = axes.length;
  const max = niceMax(Math.max(1, ...axes.map((a) => Math.max(a.current, a.previous))));
  const pt = (i, v) => {
    const ang = -Math.PI / 2 + (i * 2 * Math.PI) / n;
    return [cx + Math.cos(ang) * R * v, cy + Math.sin(ang) * R * v];
  };
  const poly = (key) => axes.map((a, i) => pt(i, a[key] / max).map((c) => c.toFixed(1)).join(",")).join(" ");
  const rings = [0.25, 0.5, 0.75, 1].map((f) =>
    `<polygon points="${axes.map((_, i) => pt(i, f).join(",")).join(" ")}" class="grid-line"/>`).join("");
  const spokes = axes.map((_, i) => { const [x, y] = pt(i, 1); return `<line x1="${cx}" y1="${cy}" x2="${x}" y2="${y}" class="grid-line"/>`; }).join("");
  const labels = axes.map((a, i) => {
    const [x, y] = pt(i, 1.16);
    const anchor = Math.abs(x - cx) < 5 ? "middle" : x > cx ? "start" : "end";
    return `<text x="${x}" y="${y + 4}" text-anchor="${anchor}" class="axis-label">${esc(a.label)}</text>`;
  }).join("");
  const dots = axes.map((a, i) => {
    const [x, y] = pt(i, a.current / max);
    const tip = `<b>${esc(a.label)}</b><br>${plural(a.current, "série")} sur 28 jours<br><span class='muted'>28 jours d'avant : ${a.previous}</span>`;
    return `<g data-tip="${esc(tip)}"><circle cx="${x}" cy="${y}" r="12" fill="transparent"/><circle cx="${x}" cy="${y}" r="4" class="radar-dot"/></g>`;
  }).join("");
  return `<svg viewBox="0 0 320 300" class="radar" role="img" aria-label="Séries par groupe musculaire">
    ${rings}${spokes}
    <text x="${cx + 4}" y="${cy - R - 2}" class="tick-label">${max}</text>
    <polygon points="${poly("previous")}" class="radar-prev"/>
    <g class="anim-radar" style="transform-origin:${cx}px ${cy}px">
      <polygon points="${poly("current")}" class="radar-cur"/>
      ${dots}
    </g>
    ${labels}
  </svg>`;
}

function roundedTopBar(x, y, w, h, r = 4) {
  if (h <= 0) return "";
  r = Math.min(r, w / 2, h);
  return `M${x},${y + h}V${y + r}Q${x},${y} ${x + r},${y}H${x + w - r}Q${x + w},${y} ${x + w},${y + r}V${y + h}Z`;
}

/** Histogramme générique : items = [{label, value, tip}] */
function barsSvg(items, { target = null, targetLabel = "", unit = "", W = 620, H = 230 } = {}) {
  const pad = { l: 40, r: 12, t: 18, b: 26 };
  const max = niceMax(Math.max(1, target ?? 0, ...items.map((d) => d.value)));
  const iw = W - pad.l - pad.r, ih = H - pad.t - pad.b;
  const band = iw / items.length, bw = Math.min(42, band * 0.62);
  const y = (v) => pad.t + ih - (v / max) * ih;
  const ticks = [0, 0.5, 1].map((f) => f * max);
  return `<svg viewBox="0 0 ${W} ${H}" class="bars" role="img">
    ${ticks.map((v) => `<line x1="${pad.l}" x2="${W - pad.r}" y1="${y(v)}" y2="${y(v)}" class="grid-line"/>
      <text x="${pad.l - 6}" y="${y(v) + 4}" text-anchor="end" class="tick-label">${fmt0(v)}${unit}</text>`).join("")}
    ${items.map((d, i) => {
      const x = pad.l + i * band + (band - bw) / 2;
      return `<g data-tip="${esc(d.tip)}">
        <rect x="${pad.l + i * band}" y="${pad.t}" width="${band}" height="${ih}" fill="transparent"/>
        <path d="${roundedTopBar(x, y(d.value), bw, ih + pad.t - y(d.value))}" class="bar anim-bar" style="--i:${i}"/>
        <text x="${x + bw / 2}" y="${H - 8}" text-anchor="middle" class="tick-label">${esc(d.label)}</text>
      </g>`;
    }).join("")}
    ${target != null ? `<line x1="${pad.l}" x2="${W - pad.r}" y1="${y(target)}" y2="${y(target)}" class="target-line"/>
      <text x="${W - pad.r}" y="${y(target) - 6}" text-anchor="end" class="target-label">${esc(targetLabel)}</text>` : ""}
  </svg>`;
}

function donutSvg(slices) {
  const total = slices.reduce((a, s) => a + s.minutes, 0);
  const live = slices.filter((s) => s.minutes > 0);
  const gap = live.length > 1 ? 0.8 : 0;
  let start = 0;
  const arcs = live.map((s) => {
    const pct = (s.minutes / total) * 100;
    const len = Math.max(0.1, pct - gap);
    const tip = `<b>${esc(s.label)}</b><br>${fmtMin(s.minutes)} · ${plural(s.sessions, "séance")}<br>${fmt0(pct)} % du temps`;
    const arc = `<circle cx="90" cy="90" r="68" pathLength="100" class="donut-seg k-${s.key}" data-len="${len}"
      stroke-dasharray="${len} ${100 - len}" stroke-dashoffset="${-start}" data-tip="${esc(tip)}"/>`;
    start += pct;
    return arc;
  }).join("");
  return `<svg viewBox="0 0 180 180" class="donut" role="img" aria-label="Répartition du temps par type de séance">
    <g transform="rotate(-90 90 90)">${arcs}</g>
    <text x="90" y="88" text-anchor="middle" class="donut-total">${fmtMin(total)}</text>
    <text x="90" y="108" text-anchor="middle" class="tick-label">au total</text>
  </svg>`;
}

function lineSvg(points) {
  const W = 620, H = 220, pad = { l: 40, r: 14, t: 16, b: 26 };
  const max = niceMax(Math.max(10, ...points.map((p) => p.duration_min)));
  const iw = W - pad.l - pad.r, ih = H - pad.t - pad.b;
  const x = (i) => pad.l + (points.length === 1 ? iw / 2 : (i / (points.length - 1)) * iw);
  const y = (v) => pad.t + ih - (v / max) * ih;
  const d = points.map((p, i) => `${i ? "L" : "M"}${x(i).toFixed(1)},${y(p.duration_min).toFixed(1)}`).join(" ");
  const area = points.length > 1 ? `${d} L${x(points.length - 1)},${pad.t + ih} L${x(0)},${pad.t + ih} Z` : "";
  return `<svg viewBox="0 0 ${W} ${H}" class="line" role="img" aria-label="Durée des dernières séances">
    ${[0, 0.5, 1].map((f) => `<line x1="${pad.l}" x2="${W - pad.r}" y1="${y(f * max)}" y2="${y(f * max)}" class="grid-line"/>
      <text x="${pad.l - 6}" y="${y(f * max) + 4}" text-anchor="end" class="tick-label">${fmt0(f * max)}′</text>`).join("")}
    <path d="${area}" class="line-area anim-fade"/>
    <path d="${d}" class="line-path anim-line" pathLength="1"/>
    ${points.map((p, i) => `<g data-tip="${esc(`<b>${esc(p.title)}</b><br>${frDate(p.date)}<br>${fmtMin(p.duration_min)} · effort ${p.rpe}/10`)}">
      <circle cx="${x(i)}" cy="${y(p.duration_min)}" r="12" fill="transparent"/>
      <circle cx="${x(i)}" cy="${y(p.duration_min)}" r="4" class="line-dot anim-fade"/></g>`).join("")}
    <text x="${pad.l}" y="${H - 8}" class="tick-label">${points.length ? shortDate(points[0].date) : ""}</text>
    <text x="${W - pad.r}" y="${H - 8}" text-anchor="end" class="tick-label">${points.length ? shortDate(points[points.length - 1].date) : ""}</text>
  </svg>`;
}

function heatmapHtml(cells) {
  const level = (m) => (m === 0 ? 0 : m < 30 ? 1 : m < 60 ? 2 : m < 90 ? 3 : 4);
  const weeks = [];
  for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7));
  return `<div class="heatmap">
    <div class="hm-days">${WEEKDAYS.map((d, i) => `<span>${i % 2 === 0 ? d : ""}</span>`).join("")}</div>
    ${weeks.map((w, wi) => `<div class="hm-week">${w.map((c) => `<span class="hm-cell l${level(c.minutes)} ${c.future ? "future" : ""}" style="--i:${wi}"
      ${c.future ? "" : `data-tip="${esc(`${frDate(c.date)}<br>${c.minutes ? fmtMin(c.minutes) : "repos"}`)}"`}></span>`).join("")}</div>`).join("")}
  </div>
  <div class="hm-legend">Moins <span class="hm-cell l0"></span><span class="hm-cell l1"></span><span class="hm-cell l2"></span><span class="hm-cell l3"></span><span class="hm-cell l4"></span> Plus</div>`;
}

function chartCard(title, sub, body, cls = "") {
  return `<div class="card chart-card ${cls}"><h3>${title}</h3>${sub ? `<p class="chart-sub">${sub}</p>` : ""}${body}</div>`;
}

function renderStats(animate) {
  const s = state.stats;
  if (!s) return;
  const g = s.game, t = s.totals;
  const pct = ((g.xp - g.level_floor) / (g.level_ceil - g.level_floor)) * 100;
  const dots = Array.from({ length: g.week_goal }, (_, i) => `<span class="goal-dot ${i < g.week_sessions ? "on" : ""}"></span>`).join("");

  const game = `
    <div class="card game-card">
      <div class="lvl">
        <div class="lvl-badge"><small>Niveau</small>${g.level}</div>
        <div class="lvl-body">
          <div class="xp-line"><b>${fmt0(g.xp)} XP</b><span class="muted">encore ${fmt0(g.level_ceil - g.xp)} XP avant le niveau ${g.level + 1}</span></div>
          <div class="xp-bar big"><span class="anim-xp" style="width:${pct}%"></span></div>
        </div>
      </div>
      <div class="game-facts">
        <div><span class="muted">Série en cours</span><b>🔥 ${plural(g.streak_weeks, "semaine")}</b><small class="muted">record : ${g.best_streak_weeks}</small></div>
        <div><span class="muted">Cette semaine</span><b>${dots}</b><small class="muted">${g.week_sessions}/${g.week_goal} séances prévues</small></div>
      </div>
      <details class="xp-help"><summary>Comment gagner de l'XP ?</summary>
        <p>Séance : 20 XP + 1 XP par tranche de 2 minutes (jusqu'à 2 h). Pesée : 5 XP. Semaine où tu atteins ton nombre de séances prévu : +50 XP. L'XP sert juste à visualiser ta régularité, rien de plus.</p>
      </details>
    </div>`;

  const kpis = `<div class="kpis">
    ${kpi("Séances", fmt0(t.sessions), t.sessions ? `durée moyenne : ${fmtMin(Math.round(t.avg_duration))}` : "")}
    ${kpi("Temps total", fmtMin(t.minutes), "")}
    ${kpi("Volume soulevé", `${fmt0(t.volume_kg)} <small>kg</small>`, "séries × reps × charge")}
    ${kpi("Effort moyen", t.sessions ? `${fmt(t.avg_rpe)} <small>/10</small>` : "—", "effort ressenti (RPE)")}
    ${t.distance_km > 0 ? kpi("Distance", `${fmt(t.distance_km)} <small>km</small>`, "") : ""}
  </div>`;

  const badges = `<div class="card">
    <h3>Badges <small class="muted">${g.badges.filter((b) => b.earned).length}/${g.badges.length}</small></h3>
    <div class="badges">${g.badges.map((b) => `<div class="badge-item ${b.earned ? "earned" : ""}" data-tip="${esc(`<b>${esc(b.label)}</b><br>${esc(b.description)}${b.earned ? "<br>✓ obtenu" : ""}`)}">
      <span class="b-icon">${b.icon}</span><span class="b-label">${esc(b.label)}</span></div>`).join("")}</div>
  </div>`;

  if (t.sessions === 0) {
    $("#stats").innerHTML = `${game}
      <div class="card empty-stats">
        <div class="empty-illus">📊</div>
        <h2>Tes stats apparaîtront ici</h2>
        <p class="muted">Enregistre ta première séance : radar musculaire, histogrammes, camembert et calendrier de régularité se rempliront au fil de tes entraînements.</p>
        <button class="primary" id="stats-first">Enregistrer une séance</button>
      </div>${badges}`;
    $("#stats-first").addEventListener("click", () => { showView("workouts"); openWorkoutForm(); });
    if (animate) animateStats();
    return;
  }

  const weekly = barsSvg(
    s.weekly.map((w) => ({ label: shortDate(w.week_start), value: w.minutes,
      tip: `<b>Semaine du ${frDate(w.week_start)}</b><br>${fmtMin(w.minutes)} · ${plural(w.sessions, "séance")}` })),
    { target: 150, targetLabel: "OMS : 150 min/sem", unit: "′" }
  );
  const weekday = barsSvg(
    s.weekday_sessions.map((v, i) => ({ label: WEEKDAYS[i], value: v, tip: `<b>${WEEKDAYS[i]}</b><br>${plural(v, "séance")}` })),
    { W: 420, H: 200 }
  );
  const legendKind = s.by_kind.map((k) => `<div class="legend-row"><span class="swatch k-${k.key}"></span>${k.label}<b>${fmtMin(k.minutes)}</b><span class="muted">${plural(k.sessions, "séance")}</span></div>`).join("");
  const records = s.records.length
    ? `<table class="records"><tr><th>Exercice</th><th>Charge max</th><th>Date</th></tr>
        ${s.records.map((r) => `<tr><td>${esc(r.exercise)}</td><td><b>${fmt(r.weight_kg)} kg</b> × ${r.reps}</td><td>${frDate(r.date)}</td></tr>`).join("")}</table>`
    : `<p class="muted">Note la charge utilisée dans tes exercices pour suivre tes records.</p>`;

  $("#stats").innerHTML = `
    ${game}
    ${kpis}
    <div class="chart-grid">
      ${chartCard("Équilibre musculaire", "Séries par groupe : 28 derniers jours <span class='legend-inline'><span class='swatch cur'></span>actuel <span class='swatch prev'></span>28 jours d'avant</span>", radarSvg(s.muscles))}
      ${chartCard("Répartition par type", "Temps passé par type de séance", `<div class="donut-wrap">${donutSvg(s.by_kind)}<div class="legend">${legendKind}</div></div>`)}
      ${chartCard("Minutes par semaine", "12 dernières semaines, comparées à la recommandation de l'OMS", weekly, "wide")}
      ${chartCard("Durée des dernières séances", "20 dernières séances (survole un point pour voir l'effort)", lineSvg(s.recent), "wide")}
      ${chartCard("Jours d'entraînement", "Nombre de séances par jour de la semaine", weekday)}
      ${chartCard("Régularité", "12 dernières semaines", heatmapHtml(s.calendar))}
      ${chartCard("Records personnels", "Charge maximale par exercice", records, "wide")}
    </div>
    ${badges}`;
  if (animate) animateStats();
}

/** Animation d'entrée des graphiques (Web Animations API). */
function animateStats() {
  if (reduceMotion()) return;
  const root = $("#stats");
  const ease = "cubic-bezier(.2,.8,.2,1)";
  root.querySelectorAll(":scope > .card, .kpi, .chart-card").forEach((el, i) =>
    el.animate([{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: 420, delay: i * 45, easing: ease, fill: "backwards" }));
  root.querySelectorAll(".anim-bar").forEach((el) =>
    el.animate([{ transform: "scaleY(0)" }, { transform: "scaleY(1)" }], { duration: 650, delay: 250 + Number(el.style.getPropertyValue("--i")) * 40, easing: ease, fill: "backwards" }));
  root.querySelectorAll(".anim-radar").forEach((el) =>
    el.animate([{ transform: "scale(0) rotate(-40deg)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 900, delay: 250, easing: ease, fill: "backwards" }));
  root.querySelectorAll(".donut-seg").forEach((el, i) => {
    const len = el.dataset.len;
    el.animate([{ strokeDasharray: `0 100` }, { strokeDasharray: `${len} ${100 - len}` }], { duration: 800, delay: 300 + i * 220, easing: ease, fill: "backwards" });
  });
  root.querySelectorAll(".anim-line").forEach((el) =>
    el.animate([{ strokeDasharray: "1 1", strokeDashoffset: 1 }, { strokeDasharray: "1 1", strokeDashoffset: 0 }], { duration: 1100, delay: 300, easing: "ease-in-out", fill: "backwards" }));
  root.querySelectorAll(".anim-fade").forEach((el) =>
    el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 500, delay: 1000, fill: "backwards" }));
  root.querySelectorAll(".hm-cell[style]").forEach((el) =>
    el.animate([{ opacity: 0, transform: "scale(.4)" }, { opacity: 1, transform: "none" }], { duration: 300, delay: 300 + Number(el.style.getPropertyValue("--i")) * 35, easing: ease, fill: "backwards" }));
  root.querySelectorAll(".anim-xp").forEach((el) =>
    el.animate([{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }], { duration: 900, delay: 150, easing: ease, fill: "backwards" }));
  root.querySelectorAll(".badge-item.earned").forEach((el, i) =>
    el.animate([{ transform: "scale(.6)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 400, delay: 600 + i * 70, easing: "cubic-bezier(.3,1.6,.5,1)", fill: "backwards" }));
}

// =====================================================================
// Réglages & synchronisation
// =====================================================================
async function refreshSync() {
  state.sync = await invoke("sync_status");
  const s = state.sync;
  const label = { local: "💾 Stockage local (cet ordinateur uniquement)", icloud: "☁️ Synchronisé avec iCloud Drive", folder: "🔄 Synchronisé via un dossier" }[s.mode];
  $("#sync-status").innerHTML = `<div><b>${label}</b></div><div class="path">${esc(s.data_path)}</div>`;
  $("#sidebar-note").textContent = s.mode === "local" ? "Tes données restent sur cet ordinateur." : s.mode === "icloud" ? "☁️ Synchro iCloud active" : "🔄 Synchro par dossier active";
  const btn = $("#sync-icloud");
  btn.disabled = !s.icloud_available || s.mode === "icloud";
  btn.title = s.icloud_available ? "" : s.os === "linux"
    ? "iCloud n'existe pas sous Linux : utilise un dossier synchronisé (Nextcloud, Syncthing, Dropbox…)."
    : "iCloud Drive introuvable. Sous Windows, installe « iCloud pour Windows » et active iCloud Drive.";
  if (!s.icloud_available) btn.textContent = "☁️ iCloud Drive indisponible sur cet ordinateur";
  $("#sync-off").hidden = s.mode === "local";
}

async function switchSync(command, args = {}) {
  $("#sync-error").textContent = "";
  try {
    state.data = await invoke(command, args);
    await refreshSync();
    await rerenderAll();
    toast(command === "disable_sync" ? "Stockage local réactivé" : "✅ Synchronisation activée : données fusionnées");
  } catch (err) {
    $("#sync-error").textContent = err;
  }
}

$("#sync-icloud").addEventListener("click", () => {
  if (confirm("Tes données locales seront fusionnées avec celles déjà présentes dans iCloud Drive (dossier « Musclo »), puis l'app utilisera ce fichier. Continuer ?"))
    switchSync("enable_icloud_sync");
});
$("#sync-off").addEventListener("click", () => {
  if (confirm("Une copie des données actuelles sera gardée sur cet ordinateur et la synchro sera coupée. Le fichier du dossier synchronisé n'est pas supprimé. Continuer ?"))
    switchSync("disable_sync");
});
$("#sync-folder-form").addEventListener("submit", (e) => {
  e.preventDefault();
  const path = e.target.elements.path.value.trim();
  if (path) switchSync("enable_folder_sync", { path });
});

async function rerenderAll() {
  if (state.data.profile) {
    fillProfile(state.data.profile);
    await refreshReport();
  }
  renderWeights();
  renderWorkouts();
  populatePlanSelect();
  await refreshStats();
}

/** Quand un autre ordinateur a modifié le fichier synchronisé, on recharge. */
async function reloadIfChanged() {
  if (!state.sync || state.sync.mode === "local" || !wForm.hidden) return;
  try {
    const d = await invoke("load_data");
    if (d.updated_at !== state.data.updated_at) {
      state.data = d;
      await rerenderAll();
      toast("🔄 Données mises à jour depuis un autre appareil");
    }
  } catch (_) { /* fichier en cours de synchro : on réessaiera */ }
}
window.addEventListener("focus", reloadIfChanged);
setInterval(() => document.visibilityState === "visible" && reloadIfChanged(), 30000);

// =====================================================================
// Animation de bienvenue (premier lancement)
// =====================================================================
function showWelcome() {
  const w = $("#welcome");
  w.hidden = false;
  w.classList.remove("closing");
  // Relance les animations CSS.
  w.querySelector(".welcome-card").replaceWith(w.querySelector(".welcome-card").cloneNode(true));
  $("#welcome-start").addEventListener("click", closeWelcome, { once: true });
  $("#welcome-start").focus();
}

async function closeWelcome() {
  const w = $("#welcome");
  w.classList.add("closing");
  setTimeout(() => (w.hidden = true), reduceMotion() ? 0 : 380);
  try { await invoke("mark_welcome_seen"); } catch (_) {}
  showView(state.data.profile ? "stats" : "profile");
}
$("#replay-welcome").addEventListener("click", showWelcome);

// =====================================================================
// Démarrage
// =====================================================================
async function init() {
  const questions = await invoke("health_questions");
  $("#health-questions").innerHTML = questions
    .map(([key, label]) => `<label><input type="checkbox" name="health_flags" value="${esc(key)}" />${esc(label)}</label>`)
    .join("");

  await refreshSync();
  try {
    state.data = await invoke("load_data");
  } catch (err) {
    showView("settings");
    $("#sync-error").textContent = err;
    throw err;
  }
  renderWeights();
  renderServices();
  renderWorkouts();
  await refreshStats();
  if (state.data.profile) {
    fillProfile(state.data.profile);
    await refreshReport();
    showView("report");
  } else {
    renderNextSession();
  }
  if (!state.sync.welcome_seen) showWelcome();
}

init().catch((err) => {
  document.body.insertAdjacentHTML("afterbegin", `<div class="alert danger" style="position:fixed;top:10px;right:10px;z-index:9">${esc(err)}</div>`);
});

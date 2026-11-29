"use strict";

const invoke = window.__TAURI__ && window.__TAURI__.core
  ? window.__TAURI__.core.invoke
  : null;

const $ = (id) => document.getElementById(id);
let latestSnapshot = null;
let toastTimeout = null;

function notify(message) {
  const toast = $("toast");
  toast.textContent = message;
  toast.classList.add("show");
  window.clearTimeout(toastTimeout);
  toastTimeout = window.setTimeout(() => toast.classList.remove("show"), 2600);
}

function formatDuration(ms) {
  const total = Math.max(0, Math.floor((ms || 0) / 1000));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  if (hours > 0) return String(hours).padStart(2, "0") + ":" + String(minutes).padStart(2, "0") + ":" + String(seconds).padStart(2, "0");
  return String(minutes).padStart(2, "0") + ":" + String(seconds).padStart(2, "0");
}

function setStatus(message) {
  $("statusMessage").textContent = message || "";
}

function renderActions(actions) {
  const list = $("activityList");
  list.replaceChildren();
  if (!actions || actions.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    const icon = document.createElement("span");
    icon.className = "empty-icon";
    icon.textContent = "⌁";
    const title = document.createElement("strong");
    title.textContent = "Nothing recorded yet";
    const hint = document.createElement("span");
    hint.textContent = "Press F7 or click Record to begin";
    empty.append(icon, title, hint);
    list.append(empty);
    return;
  }
  actions.slice(-6).reverse().forEach((item) => {
    const row = document.createElement("div");
    row.className = "activity-item";
    const time = document.createElement("span");
    time.className = "activity-time";
    time.textContent = item.time;
    const label = document.createElement("span");
    label.className = "activity-key";
    label.textContent = item.label;
    const detail = document.createElement("span");
    detail.className = "activity-detail";
    detail.textContent = item.detail;
    row.append(time, label, detail);
    list.append(row);
  });
}

function render(snapshot) {
  if (!snapshot) return;
  latestSnapshot = snapshot;
  $("actionCount").textContent = Number(snapshot.action_count || 0).toLocaleString();
  $("recordingTime").textContent = formatDuration(snapshot.duration_ms);
  $("actionFoot").textContent = snapshot.action_count === 1 ? "1 action captured" : (snapshot.action_count || 0) + " actions captured";
  $("durationFoot").textContent = snapshot.is_recording ? "Recording in progress" : "Current macro duration";

  const pill = $("statusPill");
  const mode = $("modeLabel");
  pill.className = "status-pill";
  mode.className = "state-label";
  if (snapshot.is_recording) {
    pill.classList.add("recording");
    mode.classList.add("recording");
    $("statusText").textContent = "Recording";
    mode.textContent = "Recording";
  } else if (snapshot.is_playing) {
    pill.classList.add("playing");
    mode.classList.add("playing");
    $("statusText").textContent = "Playing";
    mode.textContent = "Playing";
  } else {
    pill.classList.add("ready");
    $("statusText").textContent = "Ready";
    mode.textContent = "Idle";
  }

  $("recordButtonText").textContent = snapshot.is_recording ? "Stop recording" : "Record";
  $("recordSymbol").textContent = snapshot.is_recording ? "■" : "●";
  $("playButtonText").textContent = snapshot.is_playing ? "Stop playback" : "Play";
  $("playButton").disabled = !!snapshot.is_recording || (!snapshot.is_playing && !snapshot.action_count);
  $("clearButton").disabled = !!snapshot.is_recording || !!snapshot.is_playing || !snapshot.action_count;
  $("saveButton").disabled = !!snapshot.is_recording || !!snapshot.is_playing || !snapshot.action_count;
  $("recordButton").disabled = !!snapshot.is_playing;
  $("stopButton").disabled = !snapshot.is_playing && !snapshot.is_recording;

  if (snapshot.status_message) setStatus(snapshot.status_message);
  $("activeProfileLabel").textContent = snapshot.active_profile || "No profile selected";
  renderActions(snapshot.recent_actions || []);

  if (snapshot.settings) {
    $("captureMouseMoves").checked = !!snapshot.settings.capture_mouse_moves;
    $("stopOnUserInput").checked = snapshot.settings.stop_on_user_input !== false;
    $("speedRange").value = String(snapshot.settings.speed_percent || 100);
    $("speedValue").textContent = String(snapshot.settings.speed_percent || 100) + "%";
    const repeat = snapshot.settings.repeat_forever ? "forever" : String(snapshot.settings.repeat_count || 1);
    $("repeatMode").value = repeat;
  }
}

async function refresh() {
  if (!invoke) {
    setStatus("The Tauri runtime is not available. Run this page through the desktop app.");
    return;
  }
  try {
    const snapshot = await invoke("get_snapshot");
    render(snapshot);
  } catch (error) {
    setStatus(String(error));
  }
}

async function runCommand(command, args) {
  if (!invoke) return;
  try {
    const result = await invoke(command, args || {});
    if (result && result.action_count !== undefined) render(result);
    await refresh();
  } catch (error) {
    notify(String(error));
    setStatus(String(error));
  }
}

async function refreshMacros() {
  if (!invoke) return;
  try {
    const names = await invoke("list_macros");
    const list = $("savedList");
    list.replaceChildren();
    names.forEach((name) => {
      const item = document.createElement("span");
      item.className = "saved-item";
      const label = document.createElement("span");
      label.textContent = name;
      const load = document.createElement("button");
      load.type = "button";
      load.textContent = "Load";
      load.title = "Load macro";
      load.addEventListener("click", () => runCommand("load_macro", { name }));
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "×";
      remove.title = "Delete macro";
      remove.addEventListener("click", () => runCommand("delete_macro", { name }).then(refreshMacros));
      item.append(label, load, remove);
      list.append(item);
    });
  } catch (error) {
    setStatus(String(error));
  }
}

async function refreshProfiles() {
  if (!invoke) return;
  try {
    const names = await invoke("list_profiles");
    const list = $("profilesList");
    list.replaceChildren();
    names.forEach((name) => {
      const item = document.createElement("span");
      item.className = "saved-item";
      const label = document.createElement("span");
      label.textContent = name;
      const load = document.createElement("button");
      load.type = "button";
      load.textContent = "Load";
      load.title = "Load profile";
      load.addEventListener("click", async () => {
        await runCommand("load_profile", { name });
        await refreshProfiles();
      });
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "×";
      remove.title = "Delete profile";
      remove.addEventListener("click", () => runCommand("delete_profile", { name }).then(refreshProfiles));
      item.append(label, load, remove);
      list.append(item);
    });
  } catch (error) {
    setStatus(String(error));
  }
}

$("recordButton").addEventListener("click", () => runCommand("toggle_recording"));
$("playButton").addEventListener("click", async () => {
  if (latestSnapshot && latestSnapshot.is_playing) return runCommand("stop_playback");
  const mode = $("repeatMode").value;
  const repeatForever = mode === "forever";
  const repeatCount = repeatForever ? 1 : Number(mode);
  const speedPercent = Number($("speedRange").value);
  return runCommand("start_playback", { repeatForever, repeatCount, speedPercent });
});
$("stopButton").addEventListener("click", () => runCommand("emergency_stop"));
$("clearButton").addEventListener("click", () => runCommand("clear_macro").then(refreshMacros));
$("saveButton").addEventListener("click", () => {
  const name = $("macroName").value.trim();
  runCommand("save_macro", { name }).then(refreshMacros);
});
$("saveProfileButton").addEventListener("click", async () => {
  const name = $("profileName").value.trim();
  await runCommand("save_profile", { name });
  await refreshProfiles();
});
$("speedRange").addEventListener("input", () => {
  $("speedValue").textContent = $("speedRange").value + "%";
});
$("speedRange").addEventListener("change", () => updateSettings());
$("repeatMode").addEventListener("change", () => updateSettings());
$("captureMouseMoves").addEventListener("change", () => {
  runCommand("set_capture_mouse_moves", { enabled: $("captureMouseMoves").checked });
});
$("stopOnUserInput").addEventListener("change", () => {
  runCommand("set_stop_on_user_input", { enabled: $("stopOnUserInput").checked });
});

async function updateSettings() {
  const mode = $("repeatMode").value;
  await runCommand("update_playback_settings", {
    repeatForever: mode === "forever",
    repeatCount: mode === "forever" ? 1 : Number(mode),
    speedPercent: Number($("speedRange").value)
  });
}

if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("im-afk://state", (event) => render(event.payload));
  window.__TAURI__.event.listen("im-afk://notice", (event) => {
    if (event.payload) notify(String(event.payload));
  });
}

refresh();
refreshMacros();
refreshProfiles();
window.setInterval(refresh, 350);

"use strict";

const invoke = window.__TAURI__ && window.__TAURI__.core
  ? window.__TAURI__.core.invoke
  : null;

const $ = (id) => document.getElementById(id);
const translations = {
  en: {
    language: "Language", system: "System", macroEngine: "Automation Engine · v0.1.0", ready: "Ready", recordedActions: "Recorded actions",
    windowControls: "Window controls", minimizeWindow: "Minimize", maximizeWindow: "Maximize / restore", closeWindow: "Close window",
    waitForInputRelease: "Playback has not finished releasing its held inputs yet. Try closing again.",
    closeWaiting: "Closing is waiting for playback to release held inputs. Try closing again.",
    noActions: "No actions yet", recordingTime: "Recording time", currentMacroDuration: "Current macro duration",
    quickControls: "Quick controls", hotkeysHint: "Global hotkeys work even while im-afk is minimized", idle: "Idle",
    recordToggle: "Start / stop recording", captureHint: "Capture keyboard and mouse actions", record: "Record",
    stopRecording: "Stop recording", playToggle: "Play / stop playback", playHint: "Replay the recorded sequence",
    play: "Play", stopPlayback: "Stop playback", emergencyStop: "Emergency stop",
    emergencyHint: "Stop playback and release held inputs", stop: "Stop", lastActions: "Last recorded actions",
    latestEvents: "Latest events from the current macro", nothingRecorded: "Nothing recorded yet",
    pressF7: "Press F7 or click Record to begin", localInput: "Input stays on this device",
    clearRecording: "Clear recording", playbackSettings: "Playback settings",
    settingsHint: "Adjust how the current macro is replayed", repeat: "Repeat", infinite: "Infinite",
    once: "Once", fiveTimes: "5 times", tenTimes: "10 times", playbackSpeed: "Playback speed",
    recordMouseMovement: "Record mouse movement", stopOnInput: "Stop playback when I use the keyboard or mouse",
    targetWindow: "Target window", noTargetWindow: "No window selected", refreshWindows: "Refresh",
    targetWindowHint: "Choose the application that should receive macro input.",
    windowFocusBehavior: "When another window gets focus", focusDisabled: "Do nothing",
    focusStop: "Stop playback", focusKeep: "Switch back to target window",
    focusModeHint: "The selected window is saved in profiles. The stop-on-user-input option still takes priority.",
    targetNotOpen: "Not currently open: {title}",
    focusLostError: "Playback stopped because the selected window lost focus.",
    chooseTargetError: "Choose a target window before enabling window focus control.",
    targetUnavailableError: "The selected target window is no longer available.",
    focusBlockedError: "Windows blocked the focus switch. Playback was stopped for safety.",
    windowRefreshError: "That window is no longer available. Refresh the window list.",
    stopBeforeFocusChange: "Stop playback before changing window focus settings.",
    stopBeforeTargetChange: "Stop playback before changing the target window.",
    macroLibrary: "Macro library", macroHint: "Save recordings locally as JSON files", macroName: "Macro name",
    saveMacro: "Save macro", profiles: "Profiles", profilesHint: "Save playback settings and the current macro together",
    noProfile: "No profile selected", profileName: "Profile name", saveProfile: "Save profile",
    footer: "Windows only · Local-first · Built with Rust", load: "Load", delete: "Delete",
    actionCountOne: "1 action captured", actionCountMany: "{count} actions captured",
    eventCountOne: "1 event", eventCountMany: "{count} events",
    recording: "Recording", playing: "Playing", savedProfile: "Saved profile: {name}",
    loadedProfile: "Loaded profile: {name}", deletedProfile: "Deleted profile: {name}",
    keyDown: "Key down", keyUp: "Key up", buttonDown: "Button down", buttonUp: "Button up",
    wheel: "Wheel", horizontalWheel: "Horizontal wheel", mouse: "Mouse",
    mouseLeft: "Mouse Left", mouseRight: "Mouse Right", mouseMiddle: "Mouse Middle",
    mouseX1: "Mouse X1", mouseX2: "Mouse X2",
    runtimeMissing: "The Tauri runtime is not available. Run this page through the desktop app.",
    loadMacro: "Load macro", deleteMacro: "Delete macro", loadProfile: "Load profile", deleteProfile: "Delete profile",
    initialHotkeys: "Press F7 to record · F8 to play · F9 to stop",
    recordingActive: "Recording is active. Press F7 to finish.",
    recordingSaved: "Recording saved locally.",
    actionLimit: "Recording stopped: the 200,000-action safety limit was reached.",
    inputDetected: "Your input was detected. Stopping the macro and returning control…",
    playbackRunning: "Playback is running. Press F8 or F9 to stop.",
    stoppingPlayback: "Stopping playback and releasing held inputs…",
    emergencyRequested: "Emergency stop requested. Held inputs are being released.",
    recordingCleared: "Current recording cleared.",
    savedMacro: "Saved macro: {name}", loadedMacro: "Loaded macro: {name}", deletedMacro: "Deleted macro: {name}",
    moveTo: "Move to {coordinates}",
    macrosTab: "Macros", antiAfkTab: "Anti-AFK", antiAfkTitle: "Anti-AFK mode",
    antiAfkHint: "Generate configurable keyboard and mouse activity",
    antiAfkLocal: "Actions are sent locally to the currently focused application.",
    movementKeys: "Movement keys", keyOrder: "Key selection", randomOrder: "Random order",
    sequentialOrder: "W → A → S → D", keyIntervalRange: "Interval between key presses (seconds)",
    keyHoldRange: "Key press duration (milliseconds)", mouseMovement: "Enable mouse movement",
    mouseInterval: "Mouse movement interval (seconds)", mouseDistance: "Maximum movement distance (pixels)",
    startAntiAfk: "Start Anti-AFK", stopAntiAfk: "Stop Anti-AFK", antiAfkProfiles: "Anti-AFK profiles",
    antiAfkProfilesHint: "Save these settings separately from macro profiles",
    antiAfkProfileName: "Anti-AFK profile name", antiAfkRunning: "Active", antiAfkStopped: "Stopped",
    antiAfkTargetTitle: "Target window", backgroundMode: "Send input to this window in the background",
    backgroundModeNote: "Uses Windows window messages. Some games using Raw Input or DirectInput may ignore them; focus will not be changed.",
    refreshWindows: "Refresh", selectTargetWindow: "Select a window first",
    antiAfkSettingsSaved: "Anti-AFK settings saved.", antiAfkNoInputs: "Enable at least one key or mouse movement."
  },
  ru: {
    language: "Язык", system: "Системный", macroEngine: "Движок автоматизации · v0.1.0", ready: "Готово", recordedActions: "Записанные действия",
    windowControls: "Управление окном", minimizeWindow: "Свернуть", maximizeWindow: "Развернуть / восстановить", closeWindow: "Закрыть окно",
    waitForInputRelease: "Воспроизведение ещё отпускает зажатые клавиши. Попробуй закрыть окно ещё раз.",
    closeWaiting: "Ожидаю освобождения зажатых клавиш. Попробуй закрыть окно ещё раз.",
    noActions: "Пока нет действий", recordingTime: "Время записи", currentMacroDuration: "Длительность текущего макроса",
    quickControls: "Быстрое управление", hotkeysHint: "Глобальные клавиши работают, даже когда im-afk свёрнут", idle: "Ожидание",
    recordToggle: "Начать / остановить запись", captureHint: "Запись действий клавиатуры и мыши", record: "Запись",
    stopRecording: "Остановить запись", playToggle: "Запуск / остановка воспроизведения", playHint: "Повторить записанную последовательность",
    play: "Воспроизвести", stopPlayback: "Остановить воспроизведение", emergencyStop: "Экстренная остановка",
    emergencyHint: "Остановить воспроизведение и отпустить зажатые клавиши", stop: "Стоп", lastActions: "Последние действия",
    latestEvents: "Последние события текущего макроса", nothingRecorded: "Пока ничего не записано",
    pressF7: "Нажми F7 или кнопку записи, чтобы начать", localInput: "Ввод обрабатывается на этом устройстве",
    clearRecording: "Очистить запись", playbackSettings: "Настройки воспроизведения",
    settingsHint: "Настрой параметры повтора текущего макроса", repeat: "Повторение", infinite: "Бесконечно",
    once: "Один раз", fiveTimes: "5 раз", tenTimes: "10 раз", playbackSpeed: "Скорость воспроизведения",
    recordMouseMovement: "Записывать движения мыши", stopOnInput: "Останавливать воспроизведение при использовании клавиатуры или мыши",
    targetWindow: "Целевое окно", noTargetWindow: "Окно не выбрано", refreshWindows: "Обновить",
    targetWindowHint: "Выбери приложение, которому нужно отправлять действия макроса.",
    windowFocusBehavior: "Если другое окно получит фокус", focusDisabled: "Ничего не делать",
    focusStop: "Остановить воспроизведение", focusKeep: "Вернуться к целевому окну",
    focusModeHint: "Выбранное окно сохраняется в профилях. Остановка при пользовательском вводе имеет приоритет.",
    targetNotOpen: "Сейчас не открыто: {title}",
    focusLostError: "Воспроизведение остановлено: целевое окно потеряло фокус.",
    chooseTargetError: "Сначала выбери целевое окно.",
    targetUnavailableError: "Выбранное окно больше недоступно.",
    focusBlockedError: "Windows запретила переключение. Воспроизведение остановлено для безопасности.",
    windowRefreshError: "Окно больше недоступно. Обнови список окон.",
    stopBeforeFocusChange: "Перед изменением поведения окна останови воспроизведение.",
    stopBeforeTargetChange: "Перед сменой целевого окна останови воспроизведение.",
    macroLibrary: "Библиотека макросов", macroHint: "Сохраняй записи локально в формате JSON", macroName: "Название макроса",
    saveMacro: "Сохранить макрос", profiles: "Профили", profilesHint: "Сохраняй настройки воспроизведения вместе с текущим макросом",
    noProfile: "Профиль не выбран", profileName: "Название профиля", saveProfile: "Сохранить профиль",
    footer: "Только Windows · Локальная работа · На Rust", load: "Загрузить", delete: "Удалить",
    actionCountOne: "Записано 1 действие", actionCountMany: "Записано действий: {count}",
    eventCountOne: "1 событие", eventCountMany: "Событий: {count}",
    recording: "Идёт запись", playing: "Воспроизведение", savedProfile: "Профиль сохранён: {name}",
    loadedProfile: "Профиль загружен: {name}", deletedProfile: "Профиль удалён: {name}",
    keyDown: "Нажатие клавиши", keyUp: "Отпускание клавиши", buttonDown: "Нажатие кнопки", buttonUp: "Отпускание кнопки",
    wheel: "Колесо мыши", horizontalWheel: "Горизонтальная прокрутка", mouse: "Мышь",
    mouseLeft: "Левая кнопка мыши", mouseRight: "Правая кнопка мыши", mouseMiddle: "Средняя кнопка мыши",
    mouseX1: "Кнопка мыши X1", mouseX2: "Кнопка мыши X2",
    runtimeMissing: "Среда Tauri недоступна. Запусти страницу через приложение.",
    loadMacro: "Загрузить макрос", deleteMacro: "Удалить макрос", loadProfile: "Загрузить профиль", deleteProfile: "Удалить профиль",
    initialHotkeys: "F7 — запись · F8 — воспроизведение · F9 — стоп",
    recordingActive: "Идёт запись. Нажми F7, чтобы завершить.",
    recordingSaved: "Запись сохранена локально.",
    actionLimit: "Запись остановлена: достигнут лимит в 200 000 действий.",
    inputDetected: "Обнаружен пользовательский ввод. Макрос остановлен, управление возвращено.",
    playbackRunning: "Идёт воспроизведение. Нажми F8 или F9 для остановки.",
    stoppingPlayback: "Останавливаю воспроизведение и отпускаю зажатые клавиши…",
    emergencyRequested: "Запрошена экстренная остановка. Зажатые клавиши отпускаются.",
    recordingCleared: "Текущая запись очищена.",
    savedMacro: "Макрос сохранён: {name}", loadedMacro: "Макрос загружен: {name}", deletedMacro: "Макрос удалён: {name}",
    moveTo: "Перемещение: {coordinates}",
    macrosTab: "Макросы", antiAfkTab: "Анти-AFK", antiAfkTitle: "Режим анти-AFK",
    antiAfkHint: "Автоматические действия клавиатурой и мышью",
    antiAfkLocal: "Действия отправляются локально в активное окно.",
    movementKeys: "Клавиши движения", keyOrder: "Выбор клавиш", randomOrder: "Случайный порядок",
    sequentialOrder: "W → A → S → D", keyIntervalRange: "Интервал между нажатиями (секунды)",
    keyHoldRange: "Длительность нажатия (миллисекунды)", mouseMovement: "Включить движение мыши",
    mouseInterval: "Интервал движения мыши (секунды)", mouseDistance: "Максимальное смещение (пиксели)",
    startAntiAfk: "Запустить анти-AFK", stopAntiAfk: "Остановить анти-AFK", antiAfkProfiles: "Профили анти-AFK",
    antiAfkProfilesHint: "Эти настройки сохраняются отдельно от профилей макросов",
    antiAfkProfileName: "Название профиля анти-AFK", antiAfkRunning: "Активен", antiAfkStopped: "Остановлен",
    antiAfkTargetTitle: "Целевое окно", backgroundMode: "Отправлять ввод этому окну в фоне",
    backgroundModeNote: "Используются оконные сообщения Windows. Некоторые игры с Raw Input или DirectInput могут их игнорировать; фокус окна не переключается.",
    refreshWindows: "Обновить", selectTargetWindow: "Сначала выбери окно",
    antiAfkSettingsSaved: "Настройки анти-AFK сохранены.", antiAfkNoInputs: "Включи хотя бы одну клавишу или движение мыши."
  }
};

let languageMode = "auto";
let currentLanguage = "en";

function detectSystemLanguage() {
  const candidates = Array.isArray(navigator.languages) && navigator.languages.length
    ? navigator.languages
    : [navigator.language || "en"];
  return candidates.some((value) => String(value).toLowerCase().startsWith("ru")) ? "ru" : "en";
}

function t(key, values) {
  const dictionary = translations[currentLanguage] || translations.en;
  let value = dictionary[key] || translations.en[key] || key;
  if (values) {
    for (const [name, replacement] of Object.entries(values)) {
      value = value.replaceAll("{" + name + "}", String(replacement));
    }
  }
  return value;
}

function applyTranslations() {
  currentLanguage = languageMode === "auto" ? detectSystemLanguage() : languageMode;
  document.documentElement.lang = currentLanguage;
  document.querySelectorAll("[data-i18n]").forEach((element) => {
    const key = element.dataset.i18n;
    if (element.id === "activeProfileLabel" && latestSnapshot?.active_profile) return;
    element.textContent = t(key);
  });
  document.querySelectorAll("[data-i18n-aria]").forEach((element) => {
    element.setAttribute("aria-label", t(element.dataset.i18nAria));
  });
  document.querySelectorAll("[data-i18n-title]").forEach((element) => {
    element.title = t(element.dataset.i18nTitle);
  });
  $("languageSelect").value = languageMode;
  if (latestSnapshot) render(latestSnapshot);
}

function setLanguage(mode) {
  languageMode = ["auto", "ru", "en"].includes(mode) ? mode : "auto";
  try { localStorage.setItem("im-afk-language", languageMode); } catch (_) {}
  applyTranslations();
}

try {
  const savedLanguage = localStorage.getItem("im-afk-language");
  if (["auto", "ru", "en"].includes(savedLanguage)) languageMode = savedLanguage;
} catch (_) {}
let latestSnapshot = null;
let availableWindows = [];
let toastTimeout = null;

function notify(message) {
  const toast = $("toast");
  toast.textContent = translateMessage(message);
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

function translateMessage(message) {
  if (!message) return "";
  const exact = {
    "Ready": "ready", "Recording": "recording", "Playing": "playing", "Idle": "idle",
    "Press F7 to record · F8 to play · F9 to stop": "initialHotkeys",
    "Recording is active. Press F7 to finish.": "recordingActive",
    "Recording saved locally.": "recordingSaved",
    "Recording stopped: the 200,000-action safety limit was reached.": "actionLimit",
    "Your input was detected. Stopping the macro and returning control…": "inputDetected",
    "Playback is running. Press F8 or F9 to stop.": "playbackRunning",
    "Stopping playback and releasing held inputs…": "stoppingPlayback",
    "Emergency stop requested. Held inputs are being released.": "emergencyRequested",
    "Current recording cleared.": "recordingCleared",
    "Playback stopped because the selected window lost focus.": "focusLostError",
    "Choose a target window before enabling window focus control.": "chooseTargetError",
    "The selected target window is no longer available.": "targetUnavailableError",
    "Windows blocked the focus switch. Playback was stopped for safety.": "focusBlockedError",
    "That window is no longer available. Refresh the window list.": "windowRefreshError",
    "Stop playback before changing window focus settings.": "stopBeforeFocusChange",
    "Stop playback before changing the target window.": "stopBeforeTargetChange",
    "Playback has not finished releasing its held inputs yet. Try closing again.": "waitForInputRelease",
    "Close is waiting for playback to release held inputs. Try closing again.": "closeWaiting"
  };
  if (exact[message]) return t(exact[message]);
  const prefixes = [
    ["Saved profile: ", "savedProfile"], ["Loaded profile: ", "loadedProfile"],
    ["Deleted profile: ", "deletedProfile"], ["Saved macro: ", "savedMacro"],
    ["Loaded macro: ", "loadedMacro"], ["Deleted macro: ", "deletedMacro"]
  ];
  for (const [prefix, key] of prefixes) {
    if (message.startsWith(prefix)) return t(key, { name: message.slice(prefix.length) });
  }
  return message;
}

function setStatus(message) {
  $("statusMessage").textContent = translateMessage(message);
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
    title.textContent = t("nothingRecorded");
    const hint = document.createElement("span");
    hint.textContent = t("pressF7");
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
    label.textContent = translateActionLabel(item.label);
    const detail = document.createElement("span");
    detail.className = "activity-detail";
    detail.textContent = translateActionDetail(item.detail);
    row.append(time, label, detail);
    list.append(row);
  });
}

function translateActionLabel(label) {
  const key = ({
    "Mouse": "mouse", "Mouse Left": "mouseLeft", "Mouse Right": "mouseRight",
    "Mouse Middle": "mouseMiddle", "Mouse X1": "mouseX1", "Mouse X2": "mouseX2"
  })[label];
  return key ? t(key) : label;
}

function translateActionDetail(detail) {
  const key = ({
    "Key down": "keyDown", "Key up": "keyUp",
    "Button down": "buttonDown", "Button up": "buttonUp",
    "Wheel": "wheel", "Horizontal wheel": "horizontalWheel",
    "Mouse Left": "mouseLeft", "Mouse Right": "mouseRight",
    "Mouse Middle": "mouseMiddle", "Mouse X1": "mouseX1", "Mouse X2": "mouseX2"
  })[detail];
  if (key) return t(key);
  const movement = /^Move to (.+)$/.exec(detail);
  return movement ? t("moveTo", { coordinates: movement[1] }) : detail;
}

function render(snapshot) {
  if (!snapshot) return;
  latestSnapshot = snapshot;
  $("actionCount").textContent = Number(snapshot.action_count || 0).toLocaleString();
  $("recordingTime").textContent = formatDuration(snapshot.duration_ms);
  $("actionFoot").textContent = snapshot.action_count === 1
    ? t("actionCountOne")
    : t("actionCountMany", { count: Number(snapshot.action_count || 0).toLocaleString() });
  $("durationFoot").textContent = snapshot.is_recording ? t("recording") : t("currentMacroDuration");

  const pill = $("statusPill");
  const mode = $("modeLabel");
  pill.className = "status-pill";
  mode.className = "state-label";
  if (snapshot.is_recording) {
    pill.classList.add("recording");
    mode.classList.add("recording");
    $("statusText").textContent = t("recording");
    mode.textContent = t("recording");
  } else if (snapshot.is_playing) {
    pill.classList.add("playing");
    mode.classList.add("playing");
    $("statusText").textContent = t("playing");
    mode.textContent = t("playing");
  } else {
    pill.classList.add("ready");
    $("statusText").textContent = t("ready");
    mode.textContent = t("idle");
  }
  if (antiAfkSnapshot && antiAfkSnapshot.running) {
    pill.className = "status-pill playing";
    $("statusText").textContent = t("antiAfkRunning");
  }

  $("recordButtonText").textContent = snapshot.is_recording ? t("stopRecording") : t("record");
  $("recordSymbol").textContent = snapshot.is_recording ? "■" : "●";
  $("playButtonText").textContent = snapshot.is_playing ? t("stopPlayback") : t("play");
  const antiAfkRunning = !!(antiAfkSnapshot && antiAfkSnapshot.running);
  $("playButton").disabled = antiAfkRunning || !!snapshot.is_recording || (!snapshot.is_playing && !snapshot.action_count);
  $("clearButton").disabled = !!snapshot.is_recording || !!snapshot.is_playing || !snapshot.action_count;
  $("saveButton").disabled = !!snapshot.is_recording || !!snapshot.is_playing || !snapshot.action_count;
  $("recordButton").disabled = antiAfkRunning || !!snapshot.is_playing;
  $("stopButton").disabled = !snapshot.is_playing && !snapshot.is_recording;

  if (snapshot.status_message) setStatus(snapshot.status_message);
  $("activeProfileLabel").textContent = snapshot.active_profile || t("noProfile");
  $("recentCount").textContent = snapshot.action_count === 1
    ? t("eventCountOne")
    : t("eventCountMany", { count: Number(snapshot.action_count || 0).toLocaleString() });
  renderActions(snapshot.recent_actions || []);

  if (snapshot.settings) {
    $("captureMouseMoves").checked = !!snapshot.settings.capture_mouse_moves;
    $("stopOnUserInput").checked = snapshot.settings.stop_on_user_input !== false;
    $("speedRange").value = String(snapshot.settings.speed_percent || 100);
    $("speedValue").textContent = String(snapshot.settings.speed_percent || 100) + "%";
    const repeat = snapshot.settings.repeat_forever ? "forever" : String(snapshot.settings.repeat_count || 1);
    $("repeatMode").value = repeat;
    $("windowFocusMode").value = snapshot.settings.window_focus_mode || "disabled";
    $("windowFocusMode").disabled = !!snapshot.is_playing;
    $("targetWindow").disabled = !!snapshot.is_playing;
    syncTargetWindowSelection(snapshot.settings);
  }
}

function syncTargetWindowSelection(settings) {
  const select = $("targetWindow");
  const executablePath = settings.target_window_exe_path || "";
  const title = settings.target_window_title || "";
  if (!executablePath) {
    select.value = "";
    return;
  }

  let index = availableWindows.findIndex((window) =>
    window.executable_path.toLowerCase() === executablePath.toLowerCase()
    && window.title === title
  );
  if (index < 0) {
    index = availableWindows.findIndex((window) =>
      window.executable_path.toLowerCase() === executablePath.toLowerCase()
    );
  }
  if (index >= 0) {
    select.value = String(index);
    return;
  }

  let missing = select.querySelector('option[value="saved-missing"]');
  if (!missing) {
    missing = document.createElement("option");
    missing.value = "saved-missing";
    select.append(missing);
  }
  missing.textContent = t("targetNotOpen", { title: title || executablePath.split(/[\\/]/).pop() });
  select.value = "saved-missing";
}

async function refreshWindows() {
  if (!invoke) return;
  const select = $("targetWindow");
  try {
    const windows = await invoke("list_open_windows");
    availableWindows = Array.isArray(windows) ? windows : [];
    select.replaceChildren();
    const placeholder = document.createElement("option");
    placeholder.value = "";
    placeholder.textContent = t("noTargetWindow");
    select.append(placeholder);

    availableWindows.forEach((window, index) => {
      const option = document.createElement("option");
      option.value = String(index);
      option.textContent = window.title + " — " + window.process_name;
      select.append(option);
    });

    const antiSelect = $("antiTargetWindow");
    const previousAntiTarget = antiSelect.value;
    antiSelect.replaceChildren();
    const antiPlaceholder = document.createElement("option");
    antiPlaceholder.value = "";
    antiPlaceholder.textContent = t("noTargetWindow");
    antiSelect.append(antiPlaceholder);
    availableWindows.forEach((window, index) => {
      const option = document.createElement("option");
      option.value = String(index);
      option.textContent = window.title + " — " + window.process_name;
      antiSelect.append(option);
    });
    if (antiAfkSnapshot && antiAfkSnapshot.config) {
      const config = antiAfkSnapshot.config;
      const match = availableWindows.findIndex((window) =>
        window.executable_path === config.target_executable_path &&
        window.title === config.target_title
      );
      antiSelect.value = match >= 0 ? String(match) : (previousAntiTarget || "");
    }
    if (latestSnapshot && latestSnapshot.settings) {
      syncTargetWindowSelection(latestSnapshot.settings);
    }
  } catch (error) {
    setStatus(String(error));
  }
}

async function refresh() {
  if (!invoke) {
    setStatus(t("runtimeMissing"));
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
      load.textContent = t("load");
      load.title = t("loadMacro");
      load.addEventListener("click", () => runCommand("load_macro", { name }));
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "×";
      remove.title = t("deleteMacro");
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
      load.textContent = t("load");
      load.title = t("loadProfile");
      load.addEventListener("click", async () => {
        await runCommand("load_profile", { name });
        await refreshProfiles();
      });
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "×";
      remove.title = t("deleteProfile");
      remove.addEventListener("click", () => runCommand("delete_profile", { name }).then(refreshProfiles));
      item.append(label, load, remove);
      list.append(item);
    });
  } catch (error) {
    setStatus(String(error));
  }
}

let antiAfkSnapshot = null;

function collectAntiAfkConfig() {
  const keys = ["W", "A", "S", "D"].filter((key) => $("antiKey" + key).checked);
  const number = (id, fallback) => {
    const value = Number($(id).value);
    return Number.isFinite(value) ? value : fallback;
  };
  const selectedWindow = $("antiTargetWindow").value === ""
    ? null
    : availableWindows[Number($("antiTargetWindow").value)] || null;
  return {
    keys,
    random_order: $("antiRandomOrder").value === "random",
    min_interval_ms: Math.round(number("antiMinInterval", 8) * 1000),
    max_interval_ms: Math.round(number("antiMaxInterval", 18) * 1000),
    min_press_ms: Math.round(number("antiMinPress", 120)),
    max_press_ms: Math.round(number("antiMaxPress", 450)),
    mouse_enabled: $("antiMouseEnabled").checked,
    mouse_interval_ms: Math.round(number("antiMouseInterval", 12) * 1000),
    mouse_distance_px: Math.round(number("antiMouseDistance", 18)),
    target_executable_path: selectedWindow?.executable_path || null,
    target_title: selectedWindow?.title || null,
    background_mode: $("antiBackgroundMode").checked
  };
}

function applyAntiAfkSnapshot(snapshot) {
  if (!snapshot) return;
  antiAfkSnapshot = snapshot;
  const config = snapshot.config || {};
  const running = !!snapshot.running;
  $("antiAfkStatus").textContent = running ? t("antiAfkRunning") : t("antiAfkStopped");
  $("antiAfkStatus").classList.toggle("playing", running);
  $("startAntiAfkButton").disabled = running;
  $("stopAntiAfkButton").disabled = !running;
  $("antiAfkMessage").textContent = running ? t("antiAfkRunning") : t("antiAfkStopped");
  $("saveAntiAfkProfileButton").disabled = running;
  $("antiTargetWindow").disabled = running;
  $("antiBackgroundMode").checked = !!config.background_mode;
  $("antiBackgroundMode").disabled = running;
  const targetIndex = availableWindows.findIndex((window) =>
    window.executable_path === config.target_executable_path &&
    window.title === config.target_title
  );
  $("antiTargetWindow").value = targetIndex >= 0 ? String(targetIndex) : "";
  if (latestSnapshot) render(latestSnapshot);

  ["W", "A", "S", "D"].forEach((key) => {
    $("antiKey" + key).checked = (config.keys || []).includes(key);
    $("antiKey" + key).disabled = running;
  });
  $("antiRandomOrder").value = config.random_order === false ? "sequence" : "random";
  $("antiRandomOrder").disabled = running;
  $("antiMinInterval").value = String((config.min_interval_ms || 8000) / 1000);
  $("antiMaxInterval").value = String((config.max_interval_ms || 18000) / 1000);
  $("antiMinPress").value = String(config.min_press_ms || 120);
  $("antiMaxPress").value = String(config.max_press_ms || 450);
  ["antiMinInterval", "antiMaxInterval", "antiMinPress", "antiMaxPress"].forEach((id) => { $(id).disabled = running; });
  $("antiMouseEnabled").checked = !!config.mouse_enabled;
  $("antiMouseEnabled").disabled = running;
  $("antiMouseInterval").value = String((config.mouse_interval_ms || 12000) / 1000);
  $("antiMouseDistance").value = String(config.mouse_distance_px || 18);
  $("antiMouseInterval").disabled = running;
  $("antiMouseDistance").disabled = running;
  $("antiMouseSettings").classList.toggle("settings-disabled", running || !config.mouse_enabled);
}

async function refreshAntiAfk() {
  if (!invoke) return;
  try {
    applyAntiAfkSnapshot(await invoke("get_anti_afk_state"));
  } catch (error) {
    setStatus(String(error));
  }
}

async function persistAntiAfkConfig() {
  const snapshot = await invoke("update_anti_afk_config", { config: collectAntiAfkConfig() });
  applyAntiAfkSnapshot(snapshot);
  return snapshot;
}

async function refreshAntiAfkProfiles() {
  if (!invoke) return;
  try {
    const names = await invoke("list_anti_afk_profiles");
    const list = $("antiAfkProfilesList");
    list.replaceChildren();
    names.forEach((name) => {
      const item = document.createElement("span");
      item.className = "saved-item";
      const label = document.createElement("span");
      label.textContent = name;
      const load = document.createElement("button");
      load.type = "button";
      load.textContent = t("load");
      load.addEventListener("click", async () => {
        try {
          applyAntiAfkSnapshot(await invoke("load_anti_afk_profile", { name }));
          notify(t("loadedProfile", { name }));
        } catch (error) { notify(String(error)); }
      });
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "×";
      remove.title = t("deleteProfile");
      remove.addEventListener("click", async () => {
        try {
          await invoke("delete_anti_afk_profile", { name });
          await refreshAntiAfkProfiles();
        } catch (error) { notify(String(error)); }
      });
      item.append(label, load, remove);
      list.append(item);
    });
  } catch (error) {
    setStatus(String(error));
  }
}

async function startAntiAfk() {
  if (!invoke) return;
  try {
    await persistAntiAfkConfig();
    applyAntiAfkSnapshot(await invoke("start_anti_afk"));
    notify(t("antiAfkRunning"));
  } catch (error) {
    notify(String(error));
    setStatus(String(error));
  }
}

async function stopAntiAfk() {
  if (!invoke) return;
  try {
    applyAntiAfkSnapshot(await invoke("stop_anti_afk"));
    await refreshAntiAfk();
  } catch (error) {
    notify(String(error));
  }
}

function switchMode(mode) {
  const anti = mode === "anti-afk";
  $("macroMode").hidden = anti;
  $("antiAfkMode").hidden = !anti;
  $("macroMode").classList.toggle("active", !anti);
  $("antiAfkMode").classList.toggle("active", anti);
  $("macroTab").classList.toggle("active", !anti);
  $("antiAfkTab").classList.toggle("active", anti);
  $("macroTab").setAttribute("aria-selected", String(!anti));
  $("antiAfkTab").setAttribute("aria-selected", String(anti));
  if (anti) {
    refreshAntiAfk();
    refreshAntiAfkProfiles();
  }
}

async function runWindowCommand(command) {
  if (!invoke) return;
  try {
    await invoke(command);
  } catch (error) {
    notify(String(error));
    setStatus(String(error));
  }
}

$("windowMinimize").addEventListener("click", () => runWindowCommand("minimize_main_window"));
$("windowMaximize").addEventListener("click", () => runWindowCommand("toggle_maximize_main_window"));
$("windowClose").addEventListener("click", () => runWindowCommand("close_main_window"));

$("titlebar").addEventListener("mousedown", (event) => {
  if (event.button !== 0 || event.target.closest("button, select, input, label, .status-pill")) return;
  runWindowCommand("start_main_window_dragging");
});
$("titlebar").addEventListener("dblclick", (event) => {
  if (event.target.closest("button, select, input, label, .status-pill")) return;
  runWindowCommand("toggle_maximize_main_window");
});

$("macroTab").addEventListener("click", () => switchMode("macro"));
$("antiAfkTab").addEventListener("click", () => switchMode("anti-afk"));
$("refreshAntiTargetWindows").addEventListener("click", refreshWindows);
$("antiTargetWindow").addEventListener("change", () => {
  if ($("antiBackgroundMode").checked && !$("antiTargetWindow").value) {
    notify(t("selectTargetWindow"));
  }
});
$("startAntiAfkButton").addEventListener("click", startAntiAfk);
$("stopAntiAfkButton").addEventListener("click", stopAntiAfk);
$("antiMouseEnabled").addEventListener("change", () => {
  $("antiMouseSettings").classList.toggle("settings-disabled", !$("antiMouseEnabled").checked);
});
$("saveAntiAfkProfileButton").addEventListener("click", async () => {
  if (!invoke) return;
  try {
    await persistAntiAfkConfig();
    const name = $("antiAfkProfileName").value.trim();
    await invoke("save_anti_afk_profile", { name });
    await refreshAntiAfkProfiles();
    notify(t("savedProfile", { name }));
  } catch (error) { notify(String(error)); }
});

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
$("windowFocusMode").addEventListener("change", () => {
  runCommand("set_window_focus_mode", { mode: $("windowFocusMode").value });
});
$("targetWindow").addEventListener("change", async () => {
  const value = $("targetWindow").value;
  const selected = value !== "" && /^\d+$/.test(value) ? availableWindows[Number(value)] : null;
  await runCommand("set_target_window", {
    executablePath: selected ? selected.executable_path : null,
    title: selected ? selected.title : null
  });
  await refreshWindows();
});
$("refreshWindowsButton").addEventListener("click", refreshWindows);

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

$("languageSelect").addEventListener("change", () => setLanguage($("languageSelect").value));
applyTranslations();
refresh();
refreshMacros();
refreshProfiles();
refreshWindows();
window.setInterval(refresh, 350);

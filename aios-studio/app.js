const API = {
  health: '/api/v1/health',
  status: '/api/v1/system/status',
  intent: '/api/v1/intent',
  workflow: '/api/v1/workflow',
  login: '/api/v1/auth/login',
  register: '/api/v1/auth/register',
  me: '/api/v1/auth/me',
  voiceStart: '/api/v1/voice/start',
  voiceStop: '/api/v1/voice/stop',
  voiceTranscribe: '/api/v1/voice/transcribe',
  voiceExecuteText: '/api/v1/voice/execute-text',
  voiceStatus: '/api/v1/voice/status',
  voiceSettings: '/api/v1/voice/settings',
  ws: () => {
    const p = window.location;
    const proto = p.protocol === 'https:' ? 'wss:' : 'ws:';
    return `${proto}//${p.host}/ws/telemetry?token=${encodeURIComponent(getToken())}`;
  },
  voiceWs: () => {
    const p = window.location;
    const proto = p.protocol === 'https:' ? 'wss:' : 'ws:';
    return `${proto}//${p.host}/ws/voice?token=${encodeURIComponent(getToken())}`;
  }
};

const TOKEN_KEY = 'aios_token';
let authMode = 'login';
let authUser = null;

function getToken() {
  return localStorage.getItem(TOKEN_KEY) || '';
}

function setToken(token) {
  if (token) localStorage.setItem(TOKEN_KEY, token);
  else localStorage.removeItem(TOKEN_KEY);
}

/* Fetch wrapper that attaches the bearer token and handles 401s. */
async function apiFetch(url, options = {}) {
  const headers = Object.assign({}, options.headers || {});
  const token = getToken();
  if (token) headers['Authorization'] = 'Bearer ' + token;
  const r = await fetch(url, Object.assign({}, options, { headers }));
  if (r.status === 401) {
    setToken(null);
    showAuthScreen(true);
    throw new AuthError('Session expired — please sign in again');
  }
  return r;
}

class AuthError extends Error {}

const MAX_POINTS = 120;
let ramHistory = [];
let telemetryBuf = [];
let ws = null;
let wsReconnectTimer = null;
let wsRetryDelay = 1000;
let statusTimer = null;
let voiceWs = null;
let voiceListening = false;
let voiceAwaiting = false;

/* ── Tab Switching ── */
function switchTab(name) {
  document.querySelectorAll('.tab-content').forEach(t => t.classList.remove('active'));
  document.querySelectorAll('.nav-item').forEach(n => n.classList.remove('active'));
  document.getElementById(`tab-${name}`).classList.add('active');
  document.querySelector(`.nav-item[data-tab="${name}"]`).classList.add('active');
  if (name === 'dashboard') requestAnimationFrame(drawChart);
}

/* ── Command Palette ── */
function openCommandPalette() {
  const overlay = document.getElementById('command-overlay');
  const input = document.getElementById('command-input');
  const result = document.getElementById('command-result');
  overlay.classList.remove('hidden');
  result.classList.add('hidden');
  result.innerHTML = '';
  input.value = '';
  setTimeout(() => input.focus(), 50);
}

function closeCommandPalette(e) {
  if (e && e.target !== document.getElementById('command-overlay')) return;
  document.getElementById('command-overlay').classList.add('hidden');
}

document.addEventListener('keydown', e => {
  if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
    e.preventDefault();
    openCommandPalette();
  }
  if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'm') {
    e.preventDefault();
    toggleVoice();
  }
  if (e.key === 'Escape') {
    const overlay = document.getElementById('command-overlay');
    if (!overlay.classList.contains('hidden')) overlay.classList.add('hidden');
    const confirmOverlay = document.getElementById('confirm-overlay');
    if (!confirmOverlay.classList.contains('hidden')) dismissConfirm(false);
  }
});

document.getElementById('command-input').addEventListener('keydown', async e => {
  if (e.key !== 'Enter') return;
  const input = document.getElementById('command-input');
  const prompt = input.value.trim();
  if (!prompt) return;
  e.preventDefault();
  if (isDangerousPrompt(prompt)) {
    const ok = await askConfirm(
      `<strong>"${escapeHtml(prompt)}"</strong> will run a potentially destructive action (kill, unload or memory compaction). Proceed?`
    );
    if (!ok) { input.focus(); return; }
  }
  input.disabled = true;
  const resultDiv = document.getElementById('command-result');
  resultDiv.classList.remove('hidden');
  resultDiv.innerHTML = '<em style="color:var(--text-muted)">Executing…</em>';
  sendIntent(prompt).then(res => {
    if (res === null) {
      resultDiv.innerHTML = `<div class="result-error">Network error — is the bridge running?</div>`;
    } else if (res.error) {
      resultDiv.innerHTML = `<div class="result-error">${escapeHtml(res.error)}</div>`;
    } else {
      let caps = '';
      if (res.required_capabilities && res.required_capabilities.length) {
        caps = `<div class="caps-used">Capabilities: ${res.required_capabilities.map(c => `<span>${c}</span>`).join(', ')}</div>`;
      }
      resultDiv.innerHTML = `<div class="result-success"><strong>${escapeHtml(res.description || res.intent_type)}</strong><pre>${escapeHtml(JSON.stringify(res.result, null, 2))}</pre>${caps}</div>`;
    }
    input.disabled = false;
    input.focus();
    input.select();
  });
});

/* ── API ── */
async function sendIntent(prompt) {
  try {
    const r = await apiFetch(API.intent, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ prompt })
    });
    if (!r.ok) {
      const body = await r.json().catch(() => null);
      return body || { error: `HTTP ${r.status}: ${r.statusText}` };
    }
    return await r.json();
  } catch (e) {
    if (e instanceof AuthError) return { error: e.message };
    return null;
  }
}

async function fetchStatus() {
  try {
    const r = await apiFetch(API.status);
    return r.ok ? await r.json() : null;
  } catch { return null; }
}

function refreshStatus() {
  updateDashboard();
}

/* ── WebSocket with auto-reconnect ── */
function connectWs() {
  if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) return;

  setConnStatus('connecting');

  try {
    ws = new WebSocket(API.ws());
  } catch (e) {
    setConnStatus('error');
    scheduleReconnect();
    return;
  }

  ws.onopen = () => {
    setConnStatus('connected');
    wsRetryDelay = 1000;
  };

  ws.onmessage = e => {
    try {
      const data = JSON.parse(e.data);
      telemetryBuf.push(data);
      if (telemetryBuf.length > MAX_POINTS) telemetryBuf.shift();

      const pct = data.ram_percent != null ? data.ram_percent : 0;
      ramHistory.push(pct);
      if (ramHistory.length > MAX_POINTS) ramHistory.shift();

      if (document.getElementById('tab-dashboard').classList.contains('active')) {
        updateHealthCards(data);
        updateRamBadge(pct);
        requestAnimationFrame(drawChart);
      }
    } catch { /* ignore malformed */ }
  };

  ws.onclose = () => {
    if (document.getElementById('connection-status').classList.contains('connected')) {
      setConnStatus('connecting');
    }
    ws = null;
    scheduleReconnect();
  };

  ws.onerror = () => {
    ws && ws.close();
  };
}

function scheduleReconnect() {
  if (wsReconnectTimer) return;
  wsReconnectTimer = setTimeout(() => {
    wsReconnectTimer = null;
    connectWs();
  }, wsRetryDelay);
  wsRetryDelay = Math.min(wsRetryDelay * 1.5, 15000);
}

function setConnStatus(status) {
  const el = document.getElementById('connection-status');
  el.className = 'status-badge ' + status;
  const label = el.querySelector('.status-label');
  const labels = { connected: 'Connected', connecting: 'Reconnecting…', disconnected: 'Disconnected', error: 'Connection Error' };
  label.textContent = labels[status] || status;
}

/* ── Voice Control ── */
function voiceWsUrl() {
  return API.voiceWs();
}

function connectVoiceWs() {
  if (voiceWs && (voiceWs.readyState === WebSocket.OPEN || voiceWs.readyState === WebSocket.CONNECTING)) return;
  try {
    voiceWs = new WebSocket(voiceWsUrl());
  } catch (e) {
    return;
  }
  voiceWs.onmessage = e => {
    try {
      const data = JSON.parse(e.data);
      renderVoiceEvent(data);
    } catch { /* ignore malformed */ }
  };
  voiceWs.onclose = () => { voiceWs = null; };
}

function renderVoiceEvent(data) {
  const envelope = data.event || {};
  const phase = data.phase || envelope.phase || 'Idle';
  const event = envelope[phase] && typeof envelope[phase] === 'object' ? envelope[phase] : envelope;
  document.getElementById('voice-phase').textContent = phase;
  const listening = phase === 'Listening';
  document.getElementById('voice-mic').classList.toggle('listening', listening);
  document.getElementById('voice-mic-label').textContent = listening ? 'Stop' : 'Hold to speak';
  voiceListening = listening;

  if (phase === 'Listening' && typeof event.level?.rms === 'number') {
    document.getElementById('voice-level-bar').style.width = Math.min(100, event.level.rms * 200) + '%';
  }
  if (phase === 'Transcribed' && event.text) {
    document.getElementById('voice-transcript').value = event.text;
  }
  if (event.script) {
    const scriptEl = document.getElementById('voice-script');
    scriptEl.textContent = event.script;
    scriptEl.classList.remove('hidden');
  }
  if (event.diff) {
    const diffEl = document.getElementById('voice-diff');
    diffEl.textContent = event.diff;
    diffEl.classList.remove('hidden');
    document.getElementById('voice-diff-label').classList.remove('hidden');
  }
  const perms = event.permissions || [];
  document.getElementById('voice-permissions').textContent = perms.length
    ? 'Permissions: ' + perms.join(', ')
    : 'No permissions requested';
  voiceAwaiting = phase === 'AwaitingConfirmation';
  document.getElementById('voice-confirm').classList.toggle('hidden', !voiceAwaiting);
  if (phase === 'Completed' && event.output) {
    showVoiceNotice('Voice command completed: ' + event.output);
  }
  if (phase === 'Failed' && event.reason) {
    showVoiceNotice('Voice command failed: ' + event.reason, true);
  }
}

function renderVoiceStatus(status) {
  if (!status) return;
  const phase = status.phase || 'Idle';
  document.getElementById('voice-phase').textContent = phase;
  if (status.script) {
    const scriptEl = document.getElementById('voice-script');
    scriptEl.textContent = status.script;
    scriptEl.classList.remove('hidden');
  }
  if (status.script_diff) {
    const diffEl = document.getElementById('voice-diff');
    diffEl.textContent = status.script_diff;
    diffEl.classList.remove('hidden');
    document.getElementById('voice-diff-label').classList.remove('hidden');
  }
  const calls = status.host_calls || [];
  const auditEl = document.getElementById('voice-audit');
  if (calls.length) {
    auditEl.textContent = calls.join('\n');
    auditEl.classList.remove('hidden');
    document.getElementById('voice-audit-label').classList.remove('hidden');
  }
  const perms = status.permissions || [];
  document.getElementById('voice-permissions').textContent = perms.length
    ? 'Permissions: ' + perms.join(', ')
    : 'No permissions requested';
  voiceAwaiting = phase === 'AwaitingConfirmation';
  document.getElementById('voice-confirm').classList.toggle('hidden', !voiceAwaiting);
}

async function refreshVoiceStatus() {
  try {
    const r = await apiFetch(API.voiceStatus);
    if (r.ok) renderVoiceStatus(await r.json());
  } catch { /* status is optional */ }
}

async function voiceRequest(url, body) {
  try {
    const r = await apiFetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body || {})
    });
    const data = await r.json().catch(() => ({}));
    if (!r.ok) {
      showVoiceNotice(data.error || ('Voice request failed: HTTP ' + r.status), true);
      return null;
    }
    if (data.event) renderVoiceEvent(data.event);
    await refreshVoiceStatus();
    return data;
  } catch (e) {
    if (!(e instanceof AuthError)) showVoiceNotice('Voice bridge unreachable', true);
    return null;
  }
}

async function toggleVoice() {
  const url = voiceListening ? API.voiceStop : API.voiceStart;
  const body = voiceListening ? {} : { mode: 'toggle' };
  await voiceRequest(url, body);
}

async function runVoiceText() {
  const text = document.getElementById('voice-transcript').value.trim();
  if (!text) return;
  await voiceRequest(API.voiceExecuteText, { text, confirm: false });
}

async function confirmVoice() {
  await voiceRequest(API.voiceExecuteText, { text: '', confirm: true });
}

function showVoiceNotice(message, error) {
  const el = document.getElementById('voice-permissions');
  el.textContent = message;
  el.classList.toggle('voice-error', !!error);
  setTimeout(() => el.classList.remove('voice-error'), 4000);
}

function setVoiceSettingsStatus(message, error) {
  const el = document.getElementById('voice-settings-status');
  if (!el) return;
  el.textContent = message || '';
  el.classList.toggle('voice-error', !!error);
}

function fillVoiceSettings(settings) {
  if (!settings) return;
  document.getElementById('vs-enabled').checked = !!settings.enabled;
  document.getElementById('vs-assistant-name').value = settings.persona?.assistant_name || '';
  document.getElementById('vs-confirmation').value = settings.behavior?.confirmation_mode || 'when_privileged';
  document.getElementById('vs-stt-engine').value = settings.stt?.engine || 'auto';
  document.getElementById('vs-stt-language').value = settings.stt?.language || 'auto';
  document.getElementById('vs-max-attempts').value = settings.behavior?.max_generation_attempts ?? 2;
  document.getElementById('vs-gen-language').value = settings.generation?.language || 'auto';
  document.getElementById('vs-max-script-chars').value = settings.generation?.max_script_chars ?? 16000;
  document.getElementById('vs-max-capabilities').value = settings.generation?.max_capabilities ?? 8;
  document.getElementById('vs-prefer-offline').checked = !!settings.generation?.prefer_offline;
  document.getElementById('vs-save-workflows').checked = !!settings.behavior?.save_workflows;
  document.getElementById('vs-capture-mode').value = settings.capture?.mode || 'toggle';
  document.getElementById('vs-vad-silence').value = settings.capture?.vad_silence_ms ?? 900;
  document.getElementById('vs-vad-threshold').value = settings.capture?.vad_threshold_rms ?? 0.015;
  document.getElementById('vs-max-duration').value = settings.capture?.max_duration_ms ?? 15000;
  document.getElementById('vs-auto-approve').value = (settings.behavior?.auto_approve_capabilities || []).join(', ');
  document.getElementById('vs-denied-caps').value = (settings.behavior?.denied_capabilities || []).join(', ');
  document.getElementById('vs-local-model').value = settings.stt?.local_model_dir || '';
  document.getElementById('vs-cloud-url').value = settings.stt?.cloud_url || '';
  document.getElementById('vs-cloud-model').value = settings.stt?.cloud_model || 'whisper-1';
  document.getElementById('vs-cloud-timeout').value = settings.stt?.cloud_timeout_ms ?? 30000;
  document.getElementById('vs-cloud-max-audio').value = settings.stt?.cloud_max_audio_bytes ?? 10485760;
  document.getElementById('vs-extra-prompt').value = settings.persona?.extra_system_prompt || '';
}

function collectVoiceSettings() {
  const autoApprove = document.getElementById('vs-auto-approve').value
    .split(',')
    .map(s => s.trim())
    .filter(Boolean);
  const deniedCaps = document.getElementById('vs-denied-caps').value
    .split(',')
    .map(s => s.trim())
    .filter(Boolean);
  const localModel = document.getElementById('vs-local-model').value.trim();
  return {
    enabled: document.getElementById('vs-enabled').checked,
    capture: {
      mode: document.getElementById('vs-capture-mode').value,
      vad_silence_ms: Number(document.getElementById('vs-vad-silence').value),
      vad_threshold_rms: Number(document.getElementById('vs-vad-threshold').value),
      max_duration_ms: Number(document.getElementById('vs-max-duration').value),
    },
    stt: {
      engine: document.getElementById('vs-stt-engine').value,
      language: document.getElementById('vs-stt-language').value,
      local_model_dir: localModel || null,
      cloud_url: document.getElementById('vs-cloud-url').value.trim(),
      cloud_model: document.getElementById('vs-cloud-model').value.trim(),
      cloud_timeout_ms: Number(document.getElementById('vs-cloud-timeout').value),
      cloud_max_audio_bytes: Number(document.getElementById('vs-cloud-max-audio').value),
    },
    generation: {
      language: document.getElementById('vs-gen-language').value,
      max_script_chars: Number(document.getElementById('vs-max-script-chars').value),
      max_capabilities: Number(document.getElementById('vs-max-capabilities').value),
      prefer_offline: document.getElementById('vs-prefer-offline').checked,
    },
    behavior: {
      confirmation_mode: document.getElementById('vs-confirmation').value,
      auto_approve_capabilities: autoApprove,
      denied_capabilities: deniedCaps,
      save_workflows: document.getElementById('vs-save-workflows').checked,
      max_generation_attempts: Number(document.getElementById('vs-max-attempts').value),
    },
    persona: {
      assistant_name: document.getElementById('vs-assistant-name').value.trim(),
      extra_system_prompt: document.getElementById('vs-extra-prompt').value.trim(),
    },
  };
}

async function loadVoiceSettings() {
  try {
    setVoiceSettingsStatus('Loading...');
    const r = await apiFetch(API.voiceSettings);
    const data = await r.json().catch(() => ({}));
    if (!r.ok) throw new Error(data.error || 'Failed to load settings');
    fillVoiceSettings(data.settings);
    setVoiceSettingsStatus('Settings loaded');
  } catch (e) {
    if (!(e instanceof AuthError)) setVoiceSettingsStatus(e.message || 'Failed to load settings', true);
  }
}

async function saveVoiceSettings() {
  try {
    setVoiceSettingsStatus('Saving...');
    const settings = collectVoiceSettings();
    const r = await apiFetch(API.voiceSettings, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ settings }),
    });
    const data = await r.json().catch(() => ({}));
    if (!r.ok) throw new Error(data.error || data.details || 'Failed to save settings');
    fillVoiceSettings(data.settings);
    setVoiceSettingsStatus('Settings saved');
  } catch (e) {
    if (!(e instanceof AuthError)) setVoiceSettingsStatus(e.message || 'Failed to save settings', true);
  }
}

/* ── Dashboard Updates ── */
function updateHealthCards(data) {
  document.getElementById('sys-status').textContent = data.status || '—';
  if (data.voice_phase) {
    document.getElementById('voice-phase').textContent = data.voice_phase;
  }
}

function updateRamBadge(pct) {
  document.getElementById('ram-badge').textContent = Math.round(pct) + '%';
}

async function updateDashboard() {
  const status = await fetchStatus();
  if (!status) return;

  document.getElementById('sys-status').textContent = status.status || '—';
  document.getElementById('sys-uptime').textContent = status.watchdog ? formatUptime(status.watchdog.uptime_secs) : '—';
  document.getElementById('wd-status').textContent = status.watchdog ? status.watchdog.state : '—';
  document.getElementById('wd-uptime').textContent = status.watchdog ? formatUptime(status.watchdog.uptime_secs) : '—';

  if (status.processes) {
    document.getElementById('proc-count').textContent = status.processes.total ?? '—';
    document.getElementById('proc-detail').textContent = `${status.processes.running ?? 0} running, ${status.processes.suspended ?? 0} suspended`;
    document.getElementById('proc-badge').textContent = status.processes.total ?? 0;
    renderProcessTable(status.processes.entries || []);
  }

  if (status.resources) {
    const r = status.resources;
    document.getElementById('mem-value').textContent = r.ram_percent != null ? Math.round(r.ram_percent) + '%' : '—';
    document.getElementById('mem-detail').textContent = `${r.ram_used_mb ?? '?'} MB / ${r.ram_total_mb ?? '?'} MB`;
  }

  if (status.blocks) {
    document.getElementById('block-badge').textContent = status.blocks.total ?? 0;
    renderBlocksTable(status.blocks.entries || []);
  }

  /* push status into telemetry buffer for chart consistency */
  if (status.resources && status.resources.ram_percent != null) {
    const pct = status.resources.ram_percent;
    ramHistory.push(pct);
    if (ramHistory.length > MAX_POINTS) ramHistory.shift();
    updateRamBadge(pct);
    requestAnimationFrame(drawChart);
  }
}

/* ── Process Table ── */
function renderProcessTable(entries) {
  const tbody = document.getElementById('process-tbody');
  if (!entries.length) {
    tbody.innerHTML = '<tr><td colspan="5" class="empty-state">No data</td></tr>';
    return;
  }
  tbody.innerHTML = entries.map(p => {
    const stateCls = 'state-' + (p.state ? p.state.toLowerCase() : 'unknown');
    return `<tr>
      <td>${p.pid}</td>
      <td>${escapeHtml(p.name)}</td>
      <td>${p.ram_mb ?? '—'} MB</td>
      <td>${p.cpu_ms ?? 0} ms</td>
      <td class="${stateCls}">${escapeHtml(p.state)}</td>
    </tr>`;
  }).join('');
}

/* ── Destructive Action Confirmation ── */
const DANGEROUS_RE = /\b(kill|terminate|unload|stop|remove|delete|compact|free)\b[\w\s,@-]*/i;

let confirmResolve = null;

function isDangerousPrompt(prompt) {
  return DANGEROUS_RE.test(prompt);
}

function askConfirm(text) {
  return new Promise(resolve => {
    confirmResolve = resolve;
    document.getElementById('confirm-text').innerHTML = text;
    document.getElementById('confirm-overlay').classList.remove('hidden');
    const ok = document.getElementById('confirm-ok');
    setTimeout(() => ok.focus(), 30);
  });
}

function dismissConfirm(result) {
  document.getElementById('confirm-overlay').classList.add('hidden');
  if (confirmResolve) {
    const resolve = confirmResolve;
    confirmResolve = null;
    resolve(result);
  }
}

/* -- Blocks Table -- */
function unloadBlock(name) {
  askConfirm(
    `<strong>${escapeHtml(name)}</strong> will be unloaded and its state dropped. Proceed?`
  ).then(ok => {
    if (ok) {
      sendIntent('unload block ' + name).then(res => {
        if (res && res.error) alert('Unload failed: ' + res.error);
      });
    }
  });
}

function compactMemory() {
  askConfirm(
    'Memory compaction will be applied system-wide. Proceed?'
  ).then(ok => {
    if (ok) sendIntent('compact memory');
  });
}

/* ── Blocks Table ── */
function renderBlocksTable(entries) {
  const tbody = document.getElementById('blocks-tbody');
  if (!entries.length) {
    tbody.innerHTML = '<tr><td colspan="5" class="empty-state">No blocks loaded</td></tr>';
    return;
  }
  tbody.innerHTML = entries.map(b => {
    const stateCls = 'state-' + (b.state ? b.state.toLowerCase() : 'unknown');
    return `<tr>
      <td>${b.id}</td>
      <td>${escapeHtml(b.name)}</td>
      <td>${escapeHtml(b.version)}</td>
      <td class="${stateCls}">${escapeHtml(b.state)}</td>
      <td>
        <button class="action-btn danger" onclick="unloadBlock('${escapeHtml(b.name)}')">Stop</button>
      </td>
    </tr>`;
  }).join('');
}

/* ── Chart ── */
function drawChart() {
  const canvas = document.getElementById('ram-chart');
  if (!canvas || canvas.offsetWidth === 0) return;
  const rect = canvas.parentElement.getBoundingClientRect();
  canvas.width = rect.width - 32;
  canvas.height = 200;

  const ctx = canvas.getContext('2d');
  const w = canvas.width;
  const h = canvas.height;
  const p = { top: 16, bottom: 24, left: 40, right: 16 };
  const cw = w - p.left - p.right;
  const ch = h - p.top - p.bottom;

  ctx.clearRect(0, 0, w, h);

  const data = ramHistory.length > 0 ? ramHistory : [0];
  const maxVal = Math.max(100, ...data) * 1.1;

  /* grid lines */
  ctx.strokeStyle = '#1e1e2e';
  ctx.lineWidth = 1;
  ctx.font = '10px sans-serif';
  ctx.fillStyle = '#555577';
  ctx.textAlign = 'right';
  for (let i = 0; i <= 4; i++) {
    const y = p.top + (ch * i) / 4;
    ctx.beginPath();
    ctx.moveTo(p.left, y);
    ctx.lineTo(w - p.right, y);
    ctx.stroke();
    ctx.fillText(Math.round(maxVal - (maxVal * i) / 4) + '%', p.left - 4, y + 3);
  }

  if (data.length < 2) {
    ctx.fillStyle = '#555577';
    ctx.textAlign = 'center';
    ctx.font = '13px sans-serif';
    ctx.fillText('Waiting for data…', w / 2, h / 2);
    return;
  }

  const visible = data.slice(-MAX_POINTS);
  const len = visible.length;

  /* gradient fill */
  const grad = ctx.createLinearGradient(0, p.top, 0, p.top + ch);
  grad.addColorStop(0, 'rgba(124,111,240,0.2)');
  grad.addColorStop(1, 'rgba(124,111,240,0.02)');

  const step = cw / Math.max(len - 1, 1);

  /* fill area */
  ctx.beginPath();
  ctx.moveTo(p.left, p.top + ch);
  for (let i = 0; i < len; i++) {
    const x = p.left + i * step;
    const y = p.top + ch - (visible[i] / maxVal) * ch;
    ctx.lineTo(x, y);
  }
  ctx.lineTo(p.left + (len - 1) * step, p.top + ch);
  ctx.closePath();
  ctx.fillStyle = grad;
  ctx.fill();

  /* line */
  ctx.beginPath();
  ctx.strokeStyle = '#7c6ff0';
  ctx.lineWidth = 2;
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  for (let i = 0; i < len; i++) {
    const x = p.left + i * step;
    const y = p.top + ch - (visible[i] / maxVal) * ch;
    i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
  }
  ctx.stroke();

  /* dot on latest */
  if (len > 0) {
    const lx = p.left + (len - 1) * step;
    const ly = p.top + ch - (visible[len - 1] / maxVal) * ch;
    ctx.beginPath();
    ctx.arc(lx, ly, 3, 0, Math.PI * 2);
    ctx.fillStyle = '#7c6ff0';
    ctx.fill();
    ctx.beginPath();
    ctx.arc(lx, ly, 6, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(124,111,240,0.25)';
    ctx.fill();
  }
}

/* ── Helpers ── */
function formatUptime(secs) {
  if (secs == null) return '—';
  if (secs < 60) return `${secs}s`;
  if (secs < 3600) return `${Math.floor(secs / 60)}m ${secs % 60}s`;
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return `${h}h ${m}m`;
}

function escapeHtml(str) {
  const d = document.createElement('div');
  d.textContent = str;
  return d.innerHTML;
}

/* ── Workflow Builder ── */
const STEP_LABELS = {
  on_timer: 'On Timer',
  on_event: 'On Event',
  spawn: 'Spawn Process',
  kill: 'Kill Process',
  load_block: 'Load Block',
  unload_block: 'Unload Block',
  compact: 'Compact Memory',
  query: 'System Query'
};

const STEP_PROMPTS = {
  on_timer: 'start timer for 60 seconds',
  on_event: 'listen for system event',
  spawn: 'spawn process',
  kill: 'kill process',
  load_block: 'load block',
  unload_block: 'unload block',
  compact: 'compact memory',
  query: 'query system status'
};

let workflow = [];
let editingStep = null;

function defaultPrompt(action) {
  return STEP_PROMPTS[action] || action;
}

function addStep(action) {
  workflow.push({ action, prompt: defaultPrompt(action) });
  renderWorkflow();
}

function removeStep(index) {
  workflow.splice(index, 1);
  if (editingStep === index) editingStep = null;
  else if (editingStep > index) editingStep--;
  renderWorkflow();
}

function moveStep(index, dir) {
  const target = index + dir;
  if (target < 0 || target >= workflow.length) return;
  [workflow[index], workflow[target]] = [workflow[target], workflow[index]];
  if (editingStep === index) editingStep = target;
  else if (editingStep === target) editingStep = index;
  renderWorkflow();
}

function clearWorkflow() {
  workflow = [];
  editingStep = null;
  renderWorkflow();
  document.getElementById('workflow-result').classList.add('hidden');
}

function beginEditPrompt(index) {
  editingStep = index;
  renderWorkflow();
  setTimeout(() => {
    const inp = document.querySelector('.step-prompt-input');
    if (inp) { inp.focus(); inp.select(); }
  }, 50);
}

function commitPrompt(index) {
  const inp = document.querySelector('.step-prompt-input');
  if (inp && workflow[index]) {
    workflow[index].prompt = inp.value.trim() || defaultPrompt(workflow[index].action);
  }
  editingStep = null;
  renderWorkflow();
}

document.addEventListener('click', e => {
  if (editingStep !== null && !e.target.closest('.step-card')) {
    const inp = document.querySelector('.step-prompt-input');
    if (inp && !inp.contains(e.target)) commitPrompt(editingStep);
  }
});

function renderWorkflow() {
  const list = document.getElementById('step-list');
  const count = document.getElementById('step-count');
  const runBtn = document.getElementById('run-workflow');

  count.textContent = workflow.length + ' step' + (workflow.length !== 1 ? 's' : '');
  runBtn.disabled = workflow.length === 0;

  if (workflow.length === 0) {
    list.innerHTML = '<div class="empty-state">Add steps from the palette to build your workflow</div>';
    return;
  }

  list.innerHTML = workflow.map((s, i) => {
    const label = STEP_LABELS[s.action] || s.action;
    const icon = document.querySelector(`.palette-item[data-action="${s.action}"] .p-icon`);
    const iconHtml = icon ? icon.outerHTML : '<span class="step-icon">▶</span>';
    const isEditing = editingStep === i;
    const promptHtml = isEditing
      ? `<input class="step-prompt-input" value="${escapeHtml(s.prompt)}" onkeydown="if(event.key==='Enter')commitPrompt(${i});if(event.key==='Escape'){event.preventDefault();renderWorkflow();}">`
      : `<span class="step-prompt" onclick="beginEditPrompt(${i})" title="Click to edit prompt">${escapeHtml(s.prompt)}</span>`;
    return `<div class="step-card">
      <span class="step-handle">⠿</span>
      ${iconHtml}
      <div style="flex:1;min-width:0">
        <div class="step-label">${i + 1}. ${label}</div>
        ${promptHtml}
      </div>
      <div class="step-actions">
        <button class="step-btn" onclick="moveStep(${i}, -1)" ${i === 0 ? 'disabled' : ''} title="Move up">↑</button>
        <button class="step-btn" onclick="moveStep(${i}, 1)" ${i === workflow.length - 1 ? 'disabled' : ''} title="Move down">↓</button>
        <button class="step-btn danger" onclick="removeStep(${i})" title="Remove step">✕</button>
      </div>
    </div>`;
  }).join('');
}

/* ── Save / Load Workflows ── */
const STORAGE_KEY = 'aios_workflows';

function saveWorkflow() {
  const name = document.getElementById('workflow-name').value.trim() || 'Untitled';
  const data = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
  data[name] = workflow.map(s => ({ action: s.action, prompt: s.prompt }));
  localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  showToast(`Workflow "${name}" saved`);
}

function showLoadWorkflow() {
  const data = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
  const dropdown = document.getElementById('load-dropdown');
  const names = Object.keys(data);
  if (names.length === 0) {
    dropdown.innerHTML = '<div class="load-empty">No saved workflows</div>';
  } else {
    dropdown.innerHTML = names.map(n => `
      <div class="load-item">
        <span onclick="loadWorkflow('${escapeHtml(n)}')" style="flex:1;cursor:pointer">${escapeHtml(n)}</span>
        <span class="del-wf" onclick="event.stopPropagation();deleteWorkflow('${escapeHtml(n)}')" title="Delete">✕</span>
      </div>
    `).join('');
  }
  dropdown.classList.toggle('hidden');
}

function loadWorkflow(name) {
  const data = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
  const saved = data[name];
  if (!saved) return;
  workflow = saved.map(s => ({ action: s.action, prompt: s.prompt }));
  editingStep = null;
  document.getElementById('workflow-name').value = name;
  document.getElementById('load-dropdown').classList.add('hidden');
  document.getElementById('workflow-result').classList.add('hidden');
  renderWorkflow();
  showToast(`Workflow "${name}" loaded`);
}

function deleteWorkflow(name) {
  const data = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
  delete data[name];
  localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  showLoadWorkflow();
  showToast(`Workflow "${name}" deleted`);
}

function showToast(msg) {
  let el = document.getElementById('toast');
  if (!el) {
    el = document.createElement('div');
    el.id = 'toast';
    el.style.cssText = 'position:fixed;bottom:24px;right:24px;background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:10px 16px;font-size:13px;color:var(--text-primary);z-index:9999;box-shadow:0 8px 24px rgba(0,0,0,.3);transition:opacity .3s;opacity:0';
    document.body.appendChild(el);
  }
  el.textContent = msg;
  el.style.opacity = '1';
  clearTimeout(el._hide);
  el._hide = setTimeout(() => { el.style.opacity = '0'; }, 2500);
}

/* close load dropdown on outside click */
document.addEventListener('click', e => {
  const dd = document.getElementById('load-dropdown');
  if (dd && !dd.classList.contains('hidden') && !e.target.closest('.load-group')) {
    dd.classList.add('hidden');
  }
});

async function runWorkflow() {
  if (workflow.length === 0) return;

  const resultDiv = document.getElementById('workflow-result');
  const output = document.getElementById('workflow-output');

  const dangerousSteps = workflow.filter(s => ['kill', 'unload_block', 'compact'].includes(s.action));
  if (dangerousSteps.length > 0) {
    const names = dangerousSteps.map(s =>
      `<strong>${STEP_LABELS[s.action] || s.action}</strong><br>${escapeHtml(s.prompt)}`
    ).join('<br>');
    const ok = await askConfirm(
      `This workflow contains ${dangerousSteps.length} destructive step(s): ${names}. Proceed?`
    );
    if (!ok) return;
  }

  resultDiv.classList.remove('hidden');
  output.innerHTML = '<em style="color:var(--text-muted)">Running workflow…</em>';

  try {
    const r = await apiFetch(API.workflow, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ prompts: workflow.map(s => s.prompt) })
    });
    const data = await r.json();

    output.innerHTML = data.results.map(r => {
      const label = r.intent_type || 'Step ' + r.step;
      if (!r.success) {
        return `<div style="margin-top:8px;padding:8px 12px;border-left:3px solid var(--error);background:var(--bg-secondary);border-radius:4px">
          <strong>Step ${r.step}: ${escapeHtml(r.prompt)}</strong><br>
          <span style="color:var(--error)">${escapeHtml(r.error || 'Failed')}</span>
        </div>`;
      }
      return `<div style="margin-top:8px;padding:8px 12px;border-left:3px solid var(--success);background:var(--bg-secondary);border-radius:4px">
        <strong>Step ${r.step}: ${escapeHtml(label)}</strong><br>
        <span style="color:var(--text-secondary);font-size:12px">${escapeHtml(r.description)}</span>
        <pre style="margin-top:4px;font-size:11px;color:var(--text-muted);white-space:pre-wrap">${escapeHtml(JSON.stringify(r.result, null, 2))}</pre>
      </div>`;
    }).join('');

    output.innerHTML += `<div style="margin-top:12px;font-size:12px;color:var(--text-muted)">
      ${data.successful}/${data.total_steps} steps succeeded
    </div>`;
  } catch (e) {
    output.innerHTML = `<div style="margin-top:8px;padding:8px 12px;border-left:3px solid var(--error);background:var(--bg-secondary);border-radius:4px">
      <span style="color:var(--error)">Network error — is the bridge running?</span>
    </div>`;
  }

  resultDiv.scrollIntoView({ behavior: 'smooth', block: 'start' });
}

/* ── Authentication ── */
function showAuthScreen(visible) {
  document.getElementById('auth-screen').classList.toggle('hidden', !visible);
  if (visible) {
    document.getElementById('auth-error').classList.add('hidden');
  }
}

function showAuthMode(mode) {
  authMode = mode;
  document.getElementById('auth-tab-login').classList.toggle('active', mode === 'login');
  document.getElementById('auth-tab-register').classList.toggle('active', mode === 'register');
  document.getElementById('auth-submit').textContent = mode === 'login' ? 'Sign in' : 'Create account';
  document.getElementById('auth-password').autocomplete = mode === 'login' ? 'current-password' : 'new-password';
  document.getElementById('auth-error').classList.add('hidden');
}

function setAuthError(msg) {
  const el = document.getElementById('auth-error');
  el.textContent = msg;
  el.classList.remove('hidden');
}

async function authRequest(endpoint, username, password) {
  const r = await fetch(endpoint, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password })
  });
  const body = await r.json().catch(() => ({}));
  if (!r.ok || !body.success) {
    throw new Error(body && body.error ? body.error : `HTTP ${r.status}`);
  }
  return body;
}

async function handleAuthSubmit(e) {
  e.preventDefault();
  const username = document.getElementById('auth-username').value.trim();
  const password = document.getElementById('auth-password').value;
  const submit = document.getElementById('auth-submit');
  submit.disabled = true;
  try {
    const endpoint = authMode === 'login' ? API.login : API.register;
    const res = await authRequest(endpoint, username, password);
    setToken(res.token);
    authUser = res.username || username.toLowerCase();
    await enterApp();
  } catch (err) {
    setAuthError(err.message || 'Authentication failed');
  } finally {
    submit.disabled = false;
    document.getElementById('auth-password').value = '';
  }
  return false;
}

function logout() {
  setToken(null);
  if (voiceWs) { voiceWs.close(); voiceWs = null; }
  authUser = null;
  document.getElementById('auth-username').value = '';
  document.getElementById('auth-password').value = '';
  showAuthMode('login');
  showAuthScreen(true);
}

function updateUserBadge() {
  document.getElementById('user-name').textContent = authUser || '—';
  document.getElementById('user-avatar').textContent = (authUser || '?').charAt(0).toUpperCase();
}

async function enterApp() {
  showAuthScreen(false);
  updateUserBadge();
  connectWs();
  connectVoiceWs();
  await refreshVoiceStatus();
  await loadVoiceSettings();
  await updateDashboard();
  if (!statusTimer) {
    statusTimer = setInterval(updateDashboard, 5000);
  }
}

/* Validate a stored token; returns true if session is valid. */
async function validateSession() {
  const token = getToken();
  if (!token) return false;
  try {
    const r = await fetch(API.me, {
      headers: { 'Authorization': 'Bearer ' + token }
    });
    if (!r.ok && r.status === 401) {
      setToken(null);
      return false;
    }
    if (!r.ok) return false;
    const body = await r.json().catch(() => null);
    authUser = body && body.username ? body.username : null;
    updateUserBadge();
    return true;
  } catch {
    return true; // backend unreachable — keep local session
  }
}

async function initAuth() {
  const ok = await validateSession();
  if (ok) {
    await enterApp();
  } else {
    showAuthScreen(true);
  }
}

/* ── Init ── */
function init() {
  initAuth();
  window.addEventListener('resize', () => requestAnimationFrame(drawChart));
}

document.addEventListener('DOMContentLoaded', init);

/* Redraw chart when tab becomes visible */
const observer = new MutationObserver(() => {
  if (document.getElementById('tab-dashboard').classList.contains('active')) {
    requestAnimationFrame(drawChart);
  }
});
observer.observe(document.getElementById('tab-dashboard'), { attributes: true, attributeFilter: ['class'] });

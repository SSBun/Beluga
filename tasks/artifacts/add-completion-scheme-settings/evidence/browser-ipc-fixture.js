// 仅用于浏览器手动核对实际前端组件，模拟 IPC；不证明原生持久化。
(() => {
  const callbacks = new Map();
  const events = new Map();
  let id = 0;
  window.__schemeProbe = { failSave: false, calls: [], emit };
  function emit(name, payload = {}) {
    for (const entry of events.values()) if (entry.event === name) callbacks.get(entry.handler)?.({ event: name, payload });
  }
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
    transformCallback(callback) { callbacks.set(++id, callback); return id; },
    unregisterCallback(key) { callbacks.delete(key); },
    async invoke(command, args = {}) {
      window.__schemeProbe.calls.push({ command, args });
      if (command === 'plugin:event|listen') { events.set(++id, args); return id; }
      if (command === 'plugin:event|unlisten') { events.delete(args.eventId); return; }
      if (command === 'get_app_language') return 'en';
      if (command === 'sync_app_menu') return;
      if (command === 'app_status') return { version: '0.2.5', home: '/tmp/beluga-scheme-browser', enabled: true, accessibility: true, candidateReady: true, terminalAvailable: true, sessions: [] };
      if (command === 'get_completion_scheme') return localStorage.getItem('beluga-scheme-browser-only') || 'classic';
      if (command === 'set_completion_scheme') {
        if (window.__schemeProbe.failSave) throw new Error('Simulated write failure');
        localStorage.setItem('beluga-scheme-browser-only', args.scheme);
        emit('completion-scheme-changed');
        return;
      }
      if (command === 'autocomplete_request') {
        const request = args.request;
        const response = { id: request.id };
        if (request.getSettingsPropertyRequest) return { ...response, getSettingsPropertyResponse: { jsonBlob: JSON.stringify({ 'autocomplete.scheme': localStorage.getItem('beluga-scheme-browser-only') || 'classic', 'autocomplete.history.disableLoading': true }) } };
        if (request.positionWindowRequest) return { ...response, positionWindowResponse: { isAbove: false, isClipped: false } };
        if (request.runProcessRequest) return { ...response, runProcessResponse: { stdout: '', stderr: '', exitCode: 0 } };
        return { ...response, success: true };
      }
      return null;
    },
  };
})();

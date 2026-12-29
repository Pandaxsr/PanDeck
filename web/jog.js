// Premiere kurgu tekerleği. app.js gibi ES5 ile yazıldı.
(function () {
  'use strict';
  var P = window.DeckPanel;
  function $(id) { return document.getElementById(id); }
  var box = $('jog'), dial = $('jogDial'), face = $('jogFace'), hub = $('jogHub'), info = $('jogInfo'), modesEl = $('jogModes'), actsEl = $('jogActs');
  // ad, birim, bir adımın açısı
  var MODES = { frame: ['Kare', 'kare', 15], five: ['5 kare', 'kare', 15], cut: ['Kesim', 'kesim', 30] };
  var ACTS = [['split', 'Kes'], ['undo', 'Geri al'], ['trim-left', 'Öncesini kırp'], ['trim-right', 'Sonrasını kırp']];
  var open = false, mode = 'frame', timer = null, modeButtons = {};
  var turn = 0, rest = 0, last = 0, finger = null, total = 0;      // çevirme
  var pending = 0, busy = false, sentAt = 0, sendTimer = null;     // gönderme

  (function () {
    var s = '<svg viewBox="0 0 200 200" aria-hidden="true">', i;
    // 15° adımlar ve aralarındaki ince çizgiler birlikte döner.
    for (i = 0; i < 72; i++) {
      s += '<path transform="rotate(' + i * 5 + ' 100 100)" d="M100 7v' + (i % 3 ? '2.5' : i % 6 ? '6' : '9') +
        '" stroke="' + (i % 3 ? '#68758a' : '#d5dfed') + '" stroke-width="' + (i % 3 ? '.65' : '1.35') + '"/>';
    }
    face.innerHTML = s + '<circle cx="100" cy="37" r="13" class="seat"/>' +
      '<circle cx="100" cy="37" r="10" class="dot"/><path d="M100 7v9" class="mark"/></svg>';
  })();

  function tap(button, run) { // parmak değer değmez çalışır
    function down(e) { e.preventDefault(); button.className += ' down'; run(); }
    function up() { button.className = button.className.replace(/ ?down/g, ''); }
    button.addEventListener('touchstart', down, false);
    button.addEventListener('mousedown', down, false);
    ['touchend', 'touchcancel', 'mouseup', 'mouseleave'].forEach(function (n) { button.addEventListener(n, up, false); });
    button.addEventListener('click', function (e) { if (e.detail === 0) run(); }, false); // klavye
  }

  function status(ok, text) {
    info.className = ok ? '' : 'bad';
    info.textContent = ok ? 'Saat yönünde ileri, tersine geri' : text;
  }
  function post(action, steps, done) {
    P.call('POST', '/api/jog', { action: action, steps: steps }, function (code, d) {
      if (code === 401) return P.showPair();
      if (code === 200) status(true); else status(false, code ? d.error || 'Çalışmadı' : 'Bilgisayara ulaşılamıyor');
      if (done) done(code === 200);
    });
  }
  // Aynı anda tek istek gider; o sırada biriken adımlar sonrakinde toplu yollanır, hiçbiri kaybolmaz.
  function flush() {
    clearTimeout(sendTimer);
    if (busy || !pending) return;
    var wait = 40 - (Date.now() - sentAt);
    if (wait > 0) { sendTimer = setTimeout(flush, wait); return; }
    var n = Math.max(-100, Math.min(100, pending));
    pending -= n; busy = true; sentAt = Date.now();
    post(mode, n, function (ok) { busy = false; if (!ok) pending = 0; flush(); });
  }

  function drawHub() {
    if (finger === null || !total) hub.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true">' + P.icons.play + '</svg>';
    else hub.textContent = (total > 0 ? '+' : '−') + Math.abs(total) * (mode === 'five' ? 5 : 1);
  }
  function angle(p) {
    var r = dial.getBoundingClientRect(), x = p.clientX - r.left - r.width / 2, y = p.clientY - r.top - r.height / 2;
    return Math.sqrt(x * x + y * y) < r.width * .12 ? null : Math.atan2(y, x) * 180 / Math.PI; // tam ortada açı anlamsız
  }
  function begin(p, id) { var a = angle(p); if (finger !== null || a === null) return; finger = id; last = a; rest = 0; total = 0; }
  function follow(p) {
    var a = angle(p), step = MODES[mode][2], n;
    if (a === null) return;
    var d = a - last;
    if (d > 180) d -= 360; else if (d < -180) d += 360;
    last = a; turn = (turn + d) % 360; rest += d;
    face.style.webkitTransform = face.style.transform = 'rotate(' + turn.toFixed(1) + 'deg)';
    n = rest > 0 ? Math.floor(rest / step) : Math.ceil(rest / step);
    if (!n) return;
    rest -= n * step; total += n; pending += n;
    drawHub(); flush();
  }
  function end() { finger = null; drawHub(); }
  function touchOf(e) { for (var i = 0; i < e.changedTouches.length; i++) if (e.changedTouches[i].identifier === finger) return e.changedTouches[i]; return null; }

  dial.addEventListener('touchstart', function (e) { if (hub.contains(e.target)) return; e.preventDefault(); begin(e.changedTouches[0], e.changedTouches[0].identifier); }, false);
  dial.addEventListener('touchmove', function (e) { var t = touchOf(e); if (t) follow(t); }, false);
  ['touchend', 'touchcancel'].forEach(function (n) { dial.addEventListener(n, function (e) { if (touchOf(e)) end(); }, false); });
  dial.addEventListener('mousedown', function (e) { if (!hub.contains(e.target)) { e.preventDefault(); begin(e, 'fare'); } }, false);
  document.addEventListener('mousemove', function (e) { if (finger === 'fare') follow(e); }, false);
  document.addEventListener('mouseup', function () { if (finger === 'fare') end(); }, false);
  box.addEventListener('touchmove', function (e) { e.preventDefault(); }, { passive: false }); // sayfa kaymasın

  function setMode(m) {
    pending = 0; mode = m;
    Object.keys(MODES).forEach(function (k) { modeButtons[k].className = k === m ? 'on' : ''; modeButtons[k].setAttribute('aria-pressed', String(k === m)); });
  }
  Object.keys(MODES).forEach(function (k) {
    var b = modeButtons[k] = document.createElement('button');
    b.type = 'button'; b.textContent = MODES[k][0];
    b.addEventListener('click', function () { setMode(k); }, false);
    modesEl.appendChild(b);
  });
  ACTS.forEach(function (a) {
    var b = document.createElement('button');
    b.type = 'button';
    b.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true">' + P.icons[a[0] === 'split' ? 'cut' : a[0]] + '</svg>';
    b.appendChild(document.createTextNode(a[1]));
    tap(b, function () { post(a[0], 1); });
    actsEl.appendChild(b);
  });
  tap(hub, function () { post('play', 1); });

  // Yatayda seçenekler tekerleğin yanlarında, dikeyde altında durur.
  function layout() {
    if (!open) return;
    var W = dial.parentNode.clientWidth, H = dial.parentNode.clientHeight, wide = W > H, top = 68, size, side, x, y;
    function put(e, l, t, w) { e.style.left = l + 'px'; e.style.top = t + 'px'; e.style.width = w + 'px'; }
    function cells(e, w, h) { for (var i = 0; i < e.children.length; i++) { e.children[i].style.width = w; e.children[i].style.height = h + 'px'; } }
    if (wide) {
      side = Math.min(210, Math.max(150, W * .2));
      size = Math.min(H - top - 44, W - 2 * side - 72, 640);
      y = top + (H - top - 34 - size) / 2;
      var gap = Math.max(12, (W - size - 2 * side) / 4), h = Math.min(76, (H - top - 20) / 4);
      cells(modesEl, '100%', h); cells(actsEl, '100%', h);
      put(modesEl, gap, y + (size - 3 * h) / 2, side);
      put(actsEl, W - gap - side, y + (size - 4 * h) / 2, side);
    } else {
      size = Math.min(W - 36, H - top - 256, 640);
      y = top + Math.max(12, (H - top - 256 - size) / 2);
      side = Math.min(W - 28, 640); x = (W - side) / 2;
      cells(modesEl, '33.33%', 60); cells(actsEl, '50%', 62);
      put(modesEl, x, y + size + 48, side);
      put(actsEl, x, y + size + 112, side);
    }
    put(dial, (W - size) / 2, y, size);
    dial.style.height = size + 'px';
    info.style.top = y + size + 12 + 'px';
  }

  function check() {
    clearTimeout(timer);
    if (!open) return;
    P.call('GET', '/api/jog', null, function (code, d) {
      if (!open) return;
      if (code === 401) return P.showPair();
      status(code === 200 && d.ready, code === 200 ? 'Premiere önde değil. Bilgisayarda Premiere\'e geç.' : 'Bilgisayara ulaşılamıyor');
      timer = setTimeout(check, 2000);
    });
  }
  function close() { open = false; pending = 0; finger = null; clearTimeout(timer); clearTimeout(sendTimer); box.hidden = true; }
  function show() {
    if (open) return;
    open = true;
    box.hidden = false;
    info.textContent = '';
    setMode(mode); drawHub(); layout(); check();
  }
  window.addEventListener('resize', layout, false);
  $('jogClose').addEventListener('click', close, false);
  window.DeckJog = { open: show, close: close };
})();

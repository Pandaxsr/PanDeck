// Bekleme ekranı: cihaza bir süre dokunulmayınca saat, hava ve çalan şarkı. İlk dokunuş yalnızca uyandırır. ES5.
(function () {
  'use strict';
  var P = window.DeckPanel, D = window.DeckWidgets, el = D.el, put = D.put;
  var KEY = 'deckIdle', CHOICES = [['0', 'Kapalı'], ['1', '1 dk'], ['5', '5 dk'], ['15', '15 dk']];
  var root = el('div'), inside = el('div', 'in'), time = el('div', 'time'), date = el('div', 'date'), sky = el('div', 'sky'), song = el('div', 'song');
  var last = Date.now(), open = false, cover = null, shut = 0;
  root.id = 'idle'; root.hidden = true; root.setAttribute('role', 'button'); root.setAttribute('aria-label', 'Tuşlara dön');
  [time, date, sky, song].forEach(function (e) { inside.appendChild(e); });
  root.appendChild(inside);
  document.body.appendChild(root);

  // Süre her cihazda ayrıdır. Masada duran iPad'de 5 dakika, diğerlerinde kapalı başlar.
  function minutes() {
    var v = null;
    try { v = localStorage.getItem(KEY); } catch (e) {}
    return CHOICES.some(function (c) { return c[0] === v; }) ? v : P.kind === 'iPad' ? '5' : '0';
  }
  function choose(v) { try { localStorage.setItem(KEY, v); } catch (e) {} last = Date.now(); }

  function size() {
    var w = window.innerWidth, h = window.innerHeight, big = Math.min(w * .3, h * .36);
    time.style.fontSize = Math.round(big) + 'px';
    inside.style.fontSize = Math.round(Math.max(18, Math.min(34, big * .17))) + 'px';
  }
  function tick(now) {
    var m = now.getMinutes();
    put(time, (now.getHours() < 10 ? '0' : '') + now.getHours() + ':' + (m < 10 ? '0' : '') + m);
    put(date, D.day(now));
    // Aynı görüntü ekranda iz bırakmasın diye dakikada bir hafifçe kayar.
    inside.style.left = (m % 5 - 2) * 6 + 'px'; inside.style.top = (m % 7 - 3) * 6 + 'px';
  }
  function weather(d) {
    sky.innerHTML = '';
    if (!d || d.temp == null) return;
    var s = D.sky(d.code, d.day), art = el('i');
    art.innerHTML = s[0];
    sky.appendChild(art); sky.appendChild(el('span', '', d.temp + '°  ' + s[1]));
  }
  function music(d) {
    var s = d.song, on = s && s.playing, key = on ? [s.title, s.artist, s.image].join('|') : '';
    if (key === cover) return;
    cover = key; song.innerHTML = '';
    if (!on) return;
    if (s.image) { var i = el('img'); i.alt = ''; i.onerror = function () { i.style.display = 'none'; }; i.src = s.image; song.appendChild(i); }
    var side = el('div');
    side.appendChild(el('b', '', s.title || s.artist));
    if (s.title && s.artist) side.appendChild(el('span', '', s.artist));
    song.appendChild(side);
  }

  function show() {
    if (open) return;
    open = true; cover = null; song.innerHTML = sky.innerHTML = '';
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
    root.hidden = false; size();
    P.idle(true);
    D.use([{ b: { id: 'bekleme' }, w: { needs: 'weather', update: weather } }, { b: {}, w: { needs: 'mixer', update: music } }, { b: {}, w: { tick: tick } }]);
  }
  function close() {
    last = Date.now();
    if (!open) return;
    open = false; shut = last; root.hidden = true;
    P.idle(false);
  }
  // Yazı yazılırken, bir ekran açıkken veya eşleşme yokken araya girmez.
  function free() {
    var a = document.activeElement;
    if (a && /^(INPUT|TEXTAREA|SELECT)$/.test(a.tagName) || !P.ready()) return false;
    return ['mixer', 'pc', 'jog', 'gelen', 'sheet', 'pair', 'confirm', 'ask'].every(function (id) { var e = document.getElementById(id); return !e || e.hidden; });
  }
  setInterval(function () {
    var m = Number(minutes());
    if (!open && m && !document.hidden && Date.now() - last > m * 60000 && free()) show();
  }, 2000);

  ['touchstart', 'touchend', 'mousedown', 'mousemove', 'keydown'].forEach(function (t) { document.addEventListener(t, function () { if (!open) last = Date.now(); }, true); });
  root.addEventListener('touchmove', function (e) { e.preventDefault(); }, false);
  root.addEventListener('touchend', function (e) { e.preventDefault(); close(); }, false); // altındaki tuşa dokunuş geçmesin
  root.addEventListener('click', close, false);
  document.addEventListener('keydown', function (e) { if (open) { e.preventDefault(); close(); } }, false);
  document.addEventListener('visibilitychange', function () { if (!document.hidden) close(); }, false); // kilit açılınca doğrudan tuşlar gelir
  window.addEventListener('resize', function () { if (open) size(); }, false);

  window.DeckIdle = { choices: CHOICES, minutes: minutes, choose: choose, show: function () { if (Date.now() - shut > 400) show(); }, close: close };
})();

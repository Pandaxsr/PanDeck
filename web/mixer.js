// Ses ekranı: genel ses ve programların sesi. app.js gibi ES5 ile yazıldı.
(function () {
  'use strict';
  var P = window.DeckPanel;
  var box = document.getElementById('mixer'), list = document.getElementById('mixList');
  var rows = {}, order = '', timer = null, open = false, touching = 0;

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.appendChild(document.createTextNode(text));
    if (tag === 'button') e.type = 'button';
    return e;
  }
  var SOUND = '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.200 9a4.200 4.200 0 0 1 0 6M17.800 6.500a7.800 7.800 0 0 1 0 11"/>';
  function svg(name) { return '<svg viewBox="0 0 24 24" aria-hidden="true">' + (name === 'sound' ? SOUND : P.icons[name]) + '</svg>'; }

  function failed(status, d) {
    if (status === 401) { P.showPair(); return; }
    P.note(d.error || 'Bilgisayara ulaşılamıyor.');
  }

  function row(app) {
    var line = el('div', 'mix'), art = el('div', 'art'), track = el('div', 'track'), fill = el('div', 'fill');
    var name = el('span', 'name', app.name), value = el('span', 'value'), mute = el('button', 'mute');
    var now = { volume: app.volume, muted: app.muted }, start = null, sending = false, next = null, quiet = 0;
    function colour(c) { fill.style.backgroundColor = c === P.gray ? '#9fb8d9' : P.hsl(c, 50, 72); }
    colour(P.gray);
    if (app.image) {
      var img = el('img'); img.src = app.image; img.alt = '';
      img.onerror = function () { art.innerHTML = ''; art.appendChild(el('span', 'letter', app.name.charAt(0))); };
      P.sample(img, colour);
      art.appendChild(img);
    } else art.innerHTML = svg(app.id === 'genel' ? 'sound' : 'desktop');
    track.setAttribute('role', 'slider');
    track.setAttribute('tabindex', '0');
    track.setAttribute('aria-label', app.name);
    track.setAttribute('aria-valuemin', '0');
    track.setAttribute('aria-valuemax', '100');
    track.appendChild(fill); track.appendChild(name); track.appendChild(value);
    line.appendChild(art); line.appendChild(mute); line.appendChild(track);

    function paint() {
      fill.style.width = now.volume + '%';
      fill.setAttribute('data-level', now.volume);
      value.setAttribute('data-percent', '%' + now.volume);
      if (track.getAttribute('aria-orientation') === 'vertical') fill.style.height = now.volume + '%';
      mute.setAttribute('aria-pressed', String(!!now.muted));
      value.innerHTML = '';
      value.appendChild(document.createTextNode(now.muted ? 'Kapalı' : '%' + now.volume));
      line.className = 'mix' + (now.muted ? ' muted' : '');
      mute.innerHTML = svg(now.muted ? 'mute' : 'sound');
      mute.setAttribute('aria-label', app.name + (now.muted ? ' sesini aç' : ' sesini kapat'));
      track.setAttribute('aria-valuenow', now.volume);
      track.setAttribute('aria-valuetext', now.muted ? 'Kapalı' : 'yüzde ' + now.volume);
    }

    // Kaydırırken aynı anda tek istek gider; bitince yalnızca en son değer gönderilir.
    function send(change) {
      if (sending) { next = next || {}; for (var k in change) next[k] = change[k]; return; }
      sending = true;
      change.id = app.id;
      P.call('POST', '/api/mixer', change, function (status, d) {
        sending = false;
        quiet = Date.now() + 400;
        if (status !== 200) { next = null; failed(status, d); if (status === 500) load(); return; }
        if (next) { var n = next; next = null; send(n); }
      });
    }
    function setVolume(v) {
      v = Math.max(0, Math.min(100, Math.round(v)));
      if (v === now.volume) return;
      now.volume = v;
      if (v > 0) now.muted = false;
      paint();
      send({ volume: v });
    }

    // Ses, dokunulan yere atlamaz; parmağın hareketi kadar değişir. Kulaklıkta ani yükselme olmaz.
    function begin(x, y) {
      start = { x: x, y: y, from: now.volume, active: false, vertical: track.getAttribute('aria-orientation') === 'vertical' };
    }
    function drag(e, x, y) {
      if (!start) return;
      var dx = x - start.x, dy = y - start.y;
      if (!start.active) {
        if (Math.abs(dx) < 6 && Math.abs(dy) < 6) return;
        if (start.vertical ? Math.abs(dx) > Math.abs(dy) : Math.abs(dy) > Math.abs(dx)) { start = null; return; } // liste kaydırılıyor
        start.active = true; start.x = x; start.y = y; dx = dy = 0; touching++;
        track.className = 'track held';
      }
      e.preventDefault();
      var span = start.vertical ? track.offsetHeight : track.offsetWidth;
      if (span) setVolume(start.from + (start.vertical ? -dy : dx) * 100 / span);
    }
    function finish() {
      if (start && start.active) { touching--; quiet = Date.now() + 400; }
      start = null;
      track.className = 'track';
    }
    track.addEventListener('touchstart', function (e) { if (!start) begin(e.changedTouches[0].clientX, e.changedTouches[0].clientY); }, false);
    track.addEventListener('touchmove', function (e) { drag(e, e.targetTouches[0].clientX, e.targetTouches[0].clientY); }, false);
    track.addEventListener('touchend', finish, false);
    track.addEventListener('touchcancel', finish, false);
    track.addEventListener('mousedown', function (e) {
      e.preventDefault();
      track.focus();
      begin(e.clientX, e.clientY);
      function move(m) { drag(m, m.clientX, m.clientY); }
      function up() { finish(); document.removeEventListener('mousemove', move, false); document.removeEventListener('mouseup', up, false); }
      document.addEventListener('mousemove', move, false);
      document.addEventListener('mouseup', up, false);
    }, false);
    track.addEventListener('keydown', function (e) {
      var by = { 37: -2, 40: -2, 39: 2, 38: 2 }[e.keyCode];
      if (by) { e.preventDefault(); setVolume(now.volume + by); }
    }, false);
    mute.addEventListener('click', function () { now.muted = !now.muted; paint(); send({ muted: now.muted }); }, false);
    paint();
    return {
      line: line,
      update: function (a) {
        if (start || sending || Date.now() < quiet || (a.volume === now.volume && a.muted === now.muted)) return;
        now.volume = a.volume; now.muted = a.muted;
        paint();
      }
    };
  }

  // ---------- Çalan şarkı ----------
  var songEl = document.getElementById('song'), song = null, shown = '', acting = false, hold = 0;

  function act(action) {
    if (acting || !song) return;
    acting = true;
    if (action === 'toggle') { song.playing = !song.playing; hold = Date.now() + 1200; drawSong(song); }
    P.call('POST', '/api/song', { app: song.app, action: action }, function (status, d) {
      acting = false;
      if (status !== 200) { hold = 0; failed(status, d); }
      clearTimeout(timer);
      timer = setTimeout(load, 300);
    });
  }

  // Ekranın üstü kapağın rengini alır.
  function wash(c) { box.style.backgroundImage = c && c !== P.gray ? 'radial-gradient(ellipse at 12% 0%,' + P.hsl(c, 38, 19) + ',' + P.look().bg + ' 72%)' : 'none'; }

  function drawSong(s) {
    var key = JSON.stringify(s);
    if (key === shown) return;
    shown = key;
    song = s;
    songEl.hidden = !s;
    songEl.innerHTML = '';
    box.className = s ? 'with' : '';
    if (!s || !s.image) wash(null);
    if (!s) return;
    var art = el('div', 'cover'), none = function () { art.innerHTML = svg('music'); };
    if (s.image) {
      var img = el('img'); img.src = s.image; img.alt = ''; img.onerror = none;
      P.sample(img, function (c) { if (song === s) wash(c); });
      art.appendChild(img);
    } else none();
    var info = el('div', 'info'), keys = el('div', 'keys');
    info.appendChild(el('div', 'title', s.title || s.artist));
    if (s.title && s.artist) info.appendChild(el('div', 'artist', s.artist));
    [['prev', 'prev', 'Önceki', s.prev], ['toggle', s.playing ? 'pause' : 'start', s.playing ? 'Duraklat' : 'Oynat', s.toggle], ['next', 'next', 'Sonraki', s.next]].forEach(function (k) {
      var b = el('button', k[0]);
      b.innerHTML = svg(k[1]);
      b.setAttribute('aria-label', k[2]);
      b.disabled = !k[3];
      b.addEventListener('click', function () { act(k[0]); }, false);
      keys.appendChild(b);
    });
    info.appendChild(keys);
    songEl.appendChild(art); songEl.appendChild(info);
  }

  function draw(d) {
    // Düğmeye basınca Windows'un durumu güncellemesi biraz sürer; o arada eski hali gösterme.
    if (!(d.song && song && Date.now() < hold && d.song.app === song.app && d.song.playing !== song.playing)) drawSong(d.song);
    var all = [{ id: 'genel', name: 'Genel ses', volume: d.master.volume, muted: d.master.muted }].concat(d.apps);
    var ids = all.map(function (a) { return a.id; }).join();
    if (ids !== order) {
      if (touching) return; // sürüklenen satır yerinden oynamasın
      order = ids;
      var old = rows;
      rows = {};
      list.innerHTML = '';
      all.forEach(function (a) { rows[a.id] = old[a.id] || row(a); list.appendChild(rows[a.id].line); });
      if (!d.apps.length) list.appendChild(el('p', 'hint', 'Şu anda ses açan program yok. Bir program ses çıkarınca burada görünür.'));
    }
    all.forEach(function (a) { rows[a.id].update(a); });
  }

  function load() {
    clearTimeout(timer);
    if (!open) return;
    P.call('GET', '/api/mixer', null, function (status, d) {
      if (!open) return;
      clearTimeout(timer);
      timer = setTimeout(load, 1000);
      if (status === 200) draw(d); else if (status) failed(status, d);
    });
  }

  function close() { open = false; clearTimeout(timer); box.hidden = true; }

  document.getElementById('mixOpen').addEventListener('click', function () {
    open = true; shown = ''; order = ''; rows = {}; touching = 0;
    list.innerHTML = '';
    songEl.hidden = true;
    box.className = '';
    wash(null);
    box.hidden = false;
    load();
  }, false);
  document.getElementById('mixClose').addEventListener('click', close, false);
  window.DeckMixer = { close: close, row: row };
})();

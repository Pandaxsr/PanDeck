// Eski iPad ve iPhone'lar için bilerek ES5 ve XMLHttpRequest ile yazıldı.
(function () {
  'use strict';
  var ICONS = {
    prev: '<path d="M18 5.5v13L8.5 12zM6 5.5v13"/>',
    next: '<path d="M6 5.5v13l9.500-6.500zM18 5.500v13"/>',
    play: '<path d="M4 5.500v13L13 12zM16.500 6v12M20.500 6v12"/>',
    'volume-down': '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 12h5"/>',
    'volume-up': '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 12h5M18 9.500v5"/>',
    mute: '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM16 9.800l4.400 4.400M20.400 9.800L16 14.200"/>',
    screenshot: '<path d="M4 8.500V5a1 1 0 0 1 1-1h3.500M15.500 4H19a1 1 0 0 1 1 1v3.500M20 15.500V19a1 1 0 0 1-1 1h-3.500M8.500 20H5a1 1 0 0 1-1-1v-3.500M9 12h6M12 9v6"/>',
    copy: '<rect x="8.500" y="8.500" width="11.500" height="11.500" rx="2"/><path d="M15.500 8.500V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v7.500a2 2 0 0 0 2 2h2.500"/>',
    paste: '<path d="M9 5H7a2 2 0 0 0-2 2v11.500a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"/><rect x="9" y="3.500" width="6" height="3.500" rx="1"/><path d="M9 12h6M9 16h4"/>',
    scene: '<rect x="3.500" y="5" width="17" height="14" rx="2"/><path d="M10 9.200v5.600l4.800-2.800z"/>',
    record: '<circle cx="12" cy="12" r="8.500"/><circle cx="12" cy="12" r="4" fill="currentColor"/>',
    pause: '<path d="M8.500 5.500v13M15.500 5.500v13"/>',
    mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3"/>',
    'mic-off': '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M4 3.500l16 17"/>',
    globe: '<circle cx="12" cy="12" r="8.500"/><path d="M3.500 12h17M12 3.500c5 5 5 12 0 17M12 3.500c-5 5-5 12 0 17"/>',
    speaker: '<rect x="6" y="3" width="12" height="18" rx="2.500"/><circle cx="12" cy="14" r="3.500"/><path d="M12 7h.010"/>',
    headphones: '<path d="M4 15.500V12a8 8 0 0 1 16 0v3.500"/><rect x="3.500" y="14" width="4" height="6.500" rx="1.700"/><rect x="16.500" y="14" width="4" height="6.500" rx="1.700"/>',
    jog: '<circle cx="12" cy="12" r="8.500"/><circle cx="12" cy="12" r="3"/><path d="M12 3.500v2.500"/>',
    lock: '<rect x="5" y="10.500" width="14" height="10" rx="2"/><path d="M8 10.500V8a4 4 0 0 1 8 0v2.500"/>',
    sleep: '<path d="M19.500 14.500A8 8 0 0 1 9.500 4.500a8 8 0 1 0 10 10z"/>',
    power: '<path d="M12 3.500v8M7.200 6.700a7.500 7.500 0 1 0 9.600 0"/>',
    folder: '<path d="M3.500 18V6.500a1.500 1.500 0 0 1 1.500-1.500h4l2 2.500h8a1.500 1.500 0 0 1 1.500 1.500v9a1.500 1.500 0 0 1-1.500 1.500H5A1.500 1.500 0 0 1 3.500 18z"/>',
    star: '<path d="M12 3.800l2.500 5.200 5.700.8-4.100 4 1 5.700-5.100-2.700-5.100 2.700 1-5.700-4.100-4 5.700-.8z"/>',
    game: '<path d="M7.500 7h9a4.500 4.500 0 0 1 4.400 5.300l-.6 3.200a2.200 2.200 0 0 1-3.900 1L14.500 14.500h-5l-1.900 2a2.200 2.200 0 0 1-3.900-1l-.6-3.200A4.500 4.500 0 0 1 7.500 7zM8 9.500v3M6.500 11h3M15.500 11h2"/>',
    chat: '<path d="M4 6a1.500 1.500 0 0 1 1.500-1.500h13A1.500 1.500 0 0 1 20 6v8.500a1.500 1.500 0 0 1-1.500 1.500H11l-4.500 4v-4h-1A1.500 1.500 0 0 1 4 14.500z"/>',
    music: '<path d="M9 17.500V5.500l10-2v12"/><circle cx="6.500" cy="17.500" r="2.500"/><circle cx="16.500" cy="15.500" r="2.500"/>',
    code: '<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M13.500 5l-3 14"/>',
    save: '<path d="M4 5.500A1.500 1.500 0 0 1 5.500 4H16l4 4v10.500a1.500 1.500 0 0 1-1.500 1.500h-13A1.500 1.500 0 0 1 4 18.500zM8 4v4.500h6.500V4M7.500 20v-6.500h9V20"/>',
    undo: '<path d="M8.500 5L4 9.500 8.500 14M4 9.500h10a5.500 5.500 0 0 1 0 11h-3"/>',
    search: '<circle cx="10.500" cy="10.500" r="6.500"/><path d="M15.500 15.500L20.500 20.500"/>',
    start: '<path d="M7.500 5v14l11-7z"/>',
    redo: '<path d="M15.500 5L20 9.500 15.500 14M20 9.500H10a5.500 5.500 0 0 0 0 11h3"/>',
    left: '<path d="M14.500 5.500L8 12l6.500 6.500"/>',
    right: '<path d="M9.500 5.500L16 12l-6.500 6.500"/>',
    cut: '<circle cx="6.500" cy="6.500" r="2.500"/><circle cx="6.500" cy="17.500" r="2.500"/><path d="M8.600 8L20 17.500M8.600 16L20 6.500"/>',
    'trim-left': '<path d="M12 4v16M15.500 7.500H20v9h-4.500M9 12H3.500M6 9.500L3.500 12 6 14.500"/>',
    'trim-right': '<path d="M12 4v16M8.500 7.500H4v9h4.500M15 12h5.500M18 9.500l2.500 2.500-2.500 2.500"/>',
    transition: '<rect x="3.500" y="6" width="17" height="12" rx="1.500"/><path d="M3.500 18L20.500 6"/>',
    trash: '<path d="M4.500 6.500h15M9.500 6.500V4h5v2.500M6.500 6.500L7.500 20h9l1-13.500M10.500 10.500v5.500M13.500 10.500v5.500"/>',
    export: '<path d="M12 15V4M8 7.500L12 3.800l4 3.700M7.500 11H5v9h14v-9h-2.500"/>',
    cursor: '<path d="M6 3.500l12 9.500-5.500.8L9.500 19z"/>',
    move: '<path d="M12 3.500v17M3.500 12h17M9.500 6L12 3.500 14.500 6M9.500 18l2.500 2.500 2.500-2.500M6 9.500L3.500 12 6 14.500M18 9.500l2.500 2.500-2.500 2.500"/>',
    brush: '<path d="M20 4L10.500 13.500M12.500 15.500L20 4M10 13.500a3.500 3.500 0 0 0-4 3.500c0 1.500-1 2.500-2.500 3 4 1 8.500 0 8.500-3.500a3 3 0 0 0-2-3z"/>',
    eraser: '<path d="M8.500 19.500l-4-4a1.500 1.500 0 0 1 0-2L13 5a1.500 1.500 0 0 1 2 0l4.500 4.500a1.500 1.500 0 0 1 0 2l-8 8zM9 9l6.500 6.500M8.500 19.500H20"/>',
    lasso: '<path d="M7 15.500c-2.500-1-3.500-2.500-3.500-4.500C3.500 7.500 7.300 5 12 5s8.500 2.500 8.500 6-3.800 6-8.500 6c-1 0-2-.1-3-.3"/><circle cx="7.500" cy="16.500" r="1.800"/><path d="M7.500 18.300c0 1.200-.8 2-2 2.200"/>',
    crop: '<path d="M7 3v14h14M3 7h14v14"/>',
    text: '<path d="M5 7.500V5h14v2.500M12 5v14M9 19h6"/>',
    layer: '<path d="M12 4l8.500 4.500L12 13 3.500 8.500zM3.500 13l8.500 4.500 3-1.600M18 14v6M15 17h6"/>',
    transform: '<rect x="6" y="6" width="12" height="12"/><path d="M4 4h4v4H4zM16 4h4v4h-4zM4 16h4v4H4zM16 16h4v4h-4z" fill="currentColor"/>',
    deselect: '<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M9 9l6 6M15 9l-6 6"/>',
    home: '<path d="M4 11l8-7 8 7M6 9.500V20h12V9.500M10 20v-5.500h4V20"/>',
    clock: '<circle cx="12" cy="12" r="8.500"/><path d="M12 7v5l3.500 2"/>',
    cloud: '<path d="M7 18.500a4 4 0 0 1-.500-7.960 5.500 5.500 0 0 1 10.700-1A4.500 4.500 0 0 1 17 18.500z"/>',
    calendar: '<rect x="4" y="5.500" width="16" height="14.500" rx="2"/><path d="M4 10h16M8.500 3.500v4M15.500 3.500v4"/>',
    list: '<path d="M10 6.500h10M10 12h10M10 17.500h10M3.800 6.500l1.200 1.200 2-2.400M3.800 12l1.200 1.200 2-2.400M3.800 17.500l1.200 1.200 2-2.400"/>',
    timer: '<circle cx="12" cy="13.500" r="7.500"/><path d="M12 9.500v4l2.500 1.500M9.500 3h5"/>',
    pulse: '<path d="M3 12.500h4l2.500-7 4.500 13 2.500-6H21"/>',
    keyboard: '<rect x="2.500" y="6" width="19" height="12" rx="2"/><path d="M6 10h.01M9 10h.01M12 10h.01M15 10h.01M18 10h.01M6 14h.01M18 14h.01M9 14h6"/>',
    mouse: '<rect x="6.500" y="3" width="11" height="18" rx="5.500"/><path d="M12 6.500v3.500"/>',
    photo: '<rect x="3" y="4.500" width="18" height="15" rx="2.500"/><circle cx="8.500" cy="9.500" r="1.700"/><path d="M3.500 17l5-4.500 3.500 3 3.500-4 5 5"/>',
    camera: '<rect x="3" y="6.500" width="12.500" height="11" rx="2"/><path d="M15.500 11l5.500-3.500v9L15.500 13"/>',
    share: '<rect x="3.500" y="4.500" width="17" height="11.500" rx="1.500"/><path d="M8.500 20h7M12 13V7.500M9.500 10L12 7.500l2.500 2.500"/>',
    stream: '<circle cx="12" cy="12" r="2.500"/><path d="M8 8a5.700 5.700 0 0 0 0 8M16 8a5.700 5.700 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14"/>',
    replay: '<path d="M4.500 12a7.500 7.500 0 1 0 2.200-5.300L4 9.300M4 4.500v4.800h4.800M12 8v4.500l3 1.800"/>',
    eye: '<path d="M2.500 12C5 7.800 8.300 5.500 12 5.500s7 2.300 9.500 6.500c-2.500 4.200-5.800 6.500-9.500 6.500S5 16.200 2.500 12z"/><circle cx="12" cy="12" r="3"/>',
    phone: '<path d="M5 4h3.500l1.700 4.300-2.200 1.600a11 11 0 0 0 6 6l1.600-2.200L20 15.500V19a1.500 1.500 0 0 1-1.600 1.500A15.500 15.500 0 0 1 3.500 5.600 1.500 1.500 0 0 1 5 4z"/>',
    leave: '<path d="M10 4H5.500A1.500 1.500 0 0 0 4 5.500v13A1.500 1.500 0 0 0 5.500 20H10M9.500 12h11M16.500 7.500L21 12l-4.500 4.500"/>',
    hand: '<path d="M7.500 13V6.500a1.500 1.500 0 0 1 3 0V11V5a1.500 1.500 0 0 1 3 0v6V6.500a1.500 1.500 0 0 1 3 0V12V9a1.500 1.500 0 0 1 3 0v5.500a6 6 0 0 1-6 6h-1a6 6 0 0 1-5-2.700L4.200 14a1.500 1.500 0 0 1 2.500-1.700z"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    refresh: '<path d="M19.500 12a7.500 7.500 0 1 1-2.200-5.300L20 9.300M20 4.500v4.800h-4.800"/>',
    shuffle: '<path d="M3.500 7H7l9 10h4.500M3.500 17H7l2.500-2.800M13 10l3-3h4.500M18 4.500L20.500 7 18 9.500M18 14.500l2.500 2.500-2.500 2.500"/>',
    layout: '<rect x="3.500" y="4.500" width="17" height="15" rx="2"/><path d="M11 4.500v15M11 12h9.500"/>',
    desktop: '<rect x="3.500" y="4.500" width="17" height="11.500" rx="1.500"/><path d="M12 16v4M8.500 20h7"/>'
  };
  // ---------- Renk ----------
  // Tuş ışığı uygulama simgesinden veya işlev grubundan gelir.
  var GRAY = { h: 218, s: 16 }, HUES = {};
  [[32, 'prev next play start music shuffle'], [188, 'volume-down volume-up mute speaker headphones'], [268, 'scene record pause mic mic-off camera share hand phone stream replay eye'],
    [227, 'copy paste undo redo save search text globe plus refresh'], [27, 'left right cut trim-left trim-right transition export jog'],
    [318, 'brush eraser lasso crop layer transform deselect cursor move'], [157, 'screenshot game chat code star home clock cloud calendar list timer pulse'], [351, 'lock sleep power leave']].forEach(function (g) {
    g[1].split(' ').forEach(function (n) { HUES[n] = { h: g[0], s: 42 }; });
  });
  // Elle seçilen tuş renkleri.
  var COLORS = { kirmizi: 354, turuncu: 26, sari: 46, yesil: 145, turkuaz: 182, mavi: 216, mor: 266, pembe: 326 };
  var look = { keys: 'renkli', dim: 1, bg: '#0a0d12', css: '' };
  // Renkler ve köşeler stil dosyasında sunucuda çevrilir; yenisi inene kadar eskisi durur.
  function setLook(l) {
    if (!l) return;
    GRAY.h = l.hue; GRAY.s = 16 * l.sat;
    var first = !look.css, old = document.getElementById('css');
    if (look.css !== l.css && !first) {
      var link = document.createElement('link');
      link.rel = 'stylesheet'; link.id = 'css'; link.href = '/style.css?look=' + l.css;
      link.onload = function () { if (old.parentNode) old.parentNode.removeChild(old); if (window.DeckEdit) window.DeckEdit.refit(); layout(); };
      old.removeAttribute('id');
      old.parentNode.insertBefore(link, old.nextSibling);
    }
    document.documentElement.setAttribute('data-theme', l.theme);
    document.documentElement.setAttribute('data-keys', l.keys);
    document.documentElement.setAttribute('data-corners', l.corners);
    look = l;
  }
  function pale() { return look.theme === 'popart' || look.theme === 'zen'; } // açık zeminli temalar
  function hsl(c, s, l) { return 'hsl(' + Math.round(c.h) + ',' + Math.round(Math.min(c.s, s)) + '%,' + l + '%)'; }

  // Resmin baskın rengi. Resimler aynı adresten geldiği için canvas okunabilir.
  var sampled = {};
  function sample(img, done) {
    var src = img.getAttribute('src');
    function read() {
      if (!sampled[src]) {
        var c = GRAY;
        try {
          var n = 24, cv = document.createElement('canvas'), bins = [], all = 0, best = null, i;
          cv.width = cv.height = n;
          var g = cv.getContext('2d');
          g.drawImage(img, 0, 0, n, n);
          var d = g.getImageData(0, 0, n, n).data;
          for (i = 0; i < 12; i++) bins.push({ w: 0, x: 0, y: 0 });
          for (i = 0; i < d.length; i += 4) {
            var R = d[i], G = d[i + 1], B = d[i + 2], a = d[i + 3] / 255, hi = Math.max(R, G, B), lo = Math.min(R, G, B), t = hi - lo;
            all += a;
            if (t < 28) continue;
            var h = 60 * (hi === R ? ((G - B) / t + 6) % 6 : hi === G ? (B - R) / t + 2 : (R - G) / t + 4), w = a * t / 255 * (h > 40 && h < 80 ? 0.5 : 1), b = bins[Math.floor(h / 30) % 12];
            b.w += w; b.x += w * Math.cos(h * Math.PI / 180); b.y += w * Math.sin(h * Math.PI / 180);
          }
          bins.forEach(function (b) { if (!best || b.w > best.w) best = b; });
          if (best.w > all * 0.04) c = { h: (Math.atan2(best.y, best.x) * 180 / Math.PI + 360) % 360, s: 50 };
        } catch (e) {}
        sampled[src] = c;
      }
      done(sampled[src]);
    }
    if (sampled[src]) return done(sampled[src]);
    if (img.complete && img.naturalWidth) read(); else img.addEventListener('load', read, false);
  }

  function svg(name) { return '<svg viewBox="0 0 24 24" aria-hidden="true">' + ICONS[name] + '</svg>'; }

  // Bilgisayar bilgisi: sıcaklık derece, gerisi yüzde.
  function reading(metric, v) { v = v == null ? '–' : v; return /temp$/.test(metric) ? v + '°' : '%' + v; }

  // Grafik ve tuş göstergesi aynı donanım rengini kullanır.
  function metricColor(id) {
    return id === 'ram' ? '#c2abff' : /^(gpu|vram)/.test(id) ? '#61e1b5' : '#75caff';
  }

  // Tuşun yüzü: panel, düzenleme ekranı ve önizleme aynı görünümü kullanır.
  function face(key, b) {
    var bg = document.createElement('div'), art = document.createElement('div'), label = document.createElement('div');
    bg.className = 'bg'; art.className = 'art'; label.className = 'label';
    key.setAttribute('data-color', b.color || '');
    key.setAttribute('data-icon', b.icon || '');
    function tint(c) {
      var solid = look.keys === 'dolu';
      if (!solid) {
        var light = pale();
        var custom = look.keys === 'renkli' && c !== GRAY;
        bg.style.backgroundColor = '';
        bg.style.color = art.style.color = custom ? hsl(c, b.color ? 68 : 32, light ? 26 : 79) : '';
        return;
      }
      bg.style.backgroundColor = hsl(c, 62, c === GRAY ? 30 : c.h > 40 && c.h < 200 ? 27 : 36);
      bg.style.color = art.style.color = c === GRAY ? '#dce4f1' : 'hsl(' + Math.round(c.h) + ',95%,92%)';
    }
    var own = b.color === 'gri' ? GRAY : COLORS.hasOwnProperty(b.color) ? { h: COLORS[b.color], s: 60 } : null;
    tint(own || GRAY);
    var info = b.pc || (b.kind === 'pc' ? b.value : null);
    key.setAttribute('data-face', info ? 'metric' : 'control');
    if (info) {
      art.innerHTML = '<span class="value"></span><span class="meter"><i></i></span>';
      art.firstChild.appendChild(document.createTextNode(reading(info, null)));
      art.className += ' metric';
      if (!own) bg.style.color = art.style.color = metricColor(info);
    } else if (b.image) {
      var img = document.createElement('img');
      img.alt = '';
      img.onerror = function () { art.innerHTML = ''; art.appendChild(letter(b)); };
      img.src = b.image;
      if (!own) sample(img, tint);
      art.appendChild(img);
    } else if (b.icon && ICONS.hasOwnProperty(b.icon)) {
      art.innerHTML = svg(b.icon);
      if (!own && HUES.hasOwnProperty(b.icon)) tint(HUES[b.icon]);
    } else art.appendChild(letter(b));
    label.appendChild(document.createTextNode(b.label));
    key.innerHTML = '';
    key.appendChild(bg); key.appendChild(art); key.appendChild(label);
    if (b.hold) { var twin = document.createElement('i'); twin.className = 'twin'; key.appendChild(twin); } // basılı tutunca başka iş yapar
    return { bg: bg, art: art, label: label };
  }

  var deckEl = document.getElementById('deck');
  var pairEl = document.getElementById('pair');
  var codeEl = document.getElementById('code');
  var noteEl = document.getElementById('note');
  var barEl = document.getElementById('bar');
  var token = null, deck = null, noteTimer = null, loading = false, painters = {}, pingTimer = null, paused = false;
  var tabsEl = document.getElementById('tabs'), at = 0, states = {}, swipe = null, idle = false;
  var pinEl = document.getElementById('pin'), pinned = false, front = null, fingers = 0, guard = 0, mine = null;
  try { pinned = localStorage.getItem('deckPinned') === '1'; } catch (e) {}
  try { token = localStorage.getItem('deckToken'); } catch (e) {}

  // Bilgisayardaki cihaz listesinde görünen tür. iPad kendini Mac olarak tanıtır.
  var agent = navigator.userAgent, kind = /iPhone|iPod/.test(agent) ? 'iPhone' : /iPad/.test(agent) || /Macintosh/.test(agent) && navigator.maxTouchPoints > 1 ? 'iPad' : /Android/.test(agent) ? 'Android' : 'Bilgisayar';

  function call(method, url, body, done) {
    var x = new XMLHttpRequest(), piece = window.Blob && body instanceof window.Blob; // dosya parçası olduğu gibi gider
    x.open(method, url, true);
    x.timeout = piece ? 20000 : 10000;
    if (window.DeckDesk) x.setRequestHeader('X-Deck-Desk', window.DeckDesk); // bilgisayarın masaüstündeki sayfa
    else if (token) { x.setRequestHeader('X-Deck-Token', token); x.setRequestHeader('X-Deck-Kind', kind); }
    if (body) x.setRequestHeader('Content-Type', piece ? 'application/octet-stream' : 'application/json');
    x.onreadystatechange = function () {
      if (x.readyState !== 4) return;
      var data = {};
      try { data = JSON.parse(x.responseText); } catch (e) {}
      done(x.status, data);
    };
    x.send(piece ? body : body ? JSON.stringify(body) : null);
  }

  function note(text, stay) {
    clearTimeout(noteTimer);
    if (!text) { noteEl.className = ''; return; }
    noteEl.innerHTML = '';
    var s = document.createElement('span');
    s.appendChild(document.createTextNode(text));
    noteEl.appendChild(s);
    noteEl.className = 'show';
    if (!stay) noteTimer = setTimeout(function () { noteEl.className = ''; }, 3000);
  }

  // Bilgisayardaki "Tuşları düzenle" bu adresle açılır: tarayıcı eşleşmemişse kodu kendisi alır, sonra düzenleme ekranı gelir.
  // Kodu yalnızca bu bilgisayardan açılan sayfa alabilir; ağdaki cihazlara sunucu vermez.
  var direct = location.hash === '#duzenle' && location.hostname === '127.0.0.1', asked = false;
  if (direct && window.history.replaceState) window.history.replaceState(null, '', location.pathname);
  window.addEventListener('hashchange', function () { if (location.hash === '#duzenle') window.location.reload(); }, false); // panel bu sekmede zaten açıksa
  function pairHere() {
    asked = true;
    var x = new XMLHttpRequest();
    x.open('GET', '/api/yerel', true);
    x.timeout = 10000;
    x.setRequestHeader('X-Deck-Local', '1');
    x.onreadystatechange = function () {
      if (x.readyState !== 4) return;
      var code = '';
      try { code = JSON.parse(x.responseText).code; } catch (e) {}
      if (!code) return showPair();
      call('POST', '/api/pair', { code: code }, function (status, data) {
        if (status !== 200) return showPair();
        token = data.token;
        store('deckToken', token);
        load();
      });
    };
    x.send();
  }

  function showPair() {
    if (document.getElementById('masa')) return;
    if (direct && !asked) { token = null; return pairHere(); }
    token = null; deck = null; warn([]);
    if (window.DeckIdle) window.DeckIdle.close();
    window.DeckWidgets.use([]);
    document.getElementById('ask').hidden = true;
    if (window.DeckEdit) window.DeckEdit.close();
    if (window.DeckMixer) window.DeckMixer.close();
    if (window.DeckPc) window.DeckPc.close();
    if (window.DeckJog) window.DeckJog.close();
    if (window.DeckInbox) window.DeckInbox.close();
    closeConfirm();
    barEl.hidden = true;
    deckEl.hidden = true;
    pairEl.hidden = false;
  }

  var offline = false, pinging = false;
  function setOffline(on) {
    if (on === offline) return;
    offline = on;
    deckEl.className = on ? 'grid offline' : 'grid';
    if (on) note('Bilgisayara ulaşılamıyor, yeniden deneniyor. PanDeck açık mı, aynı ağda mısın?', true);
    else noteEl.className = '';
  }

  function layout() { if (deck) place(deckEl, deck.pages[at].columns); }

  // ---------- Sayfalar ----------
  function store(key, value) { try { localStorage.setItem(key, value); } catch (e) {} }

  // Cihaz son baktığı sayfayı hatırlar; sıra değişmişse adından bulur.
  function remembered(pages) {
    var i = 0, name = null;
    try { i = parseInt(localStorage.getItem('deckPage'), 10) || 0; name = localStorage.getItem('deckPageName'); } catch (e) {}
    if (pages[i] && (name === null || pages[i].name === name)) return i;
    for (var k = 0; k < pages.length; k++) if (pages[k].name === name) return k;
    return 0;
  }

  function drawTabs(box, pages, current, pick) {
    box.innerHTML = '';
    pages.forEach(function (p, i) {
      var t = document.createElement('button');
      t.type = 'button';
      t.className = i === current ? 'on' : '';
      if (i === current) t.setAttribute('aria-current', 'page');
      t.appendChild(document.createTextNode(p.name));
      t.addEventListener('click', function () { pick(i); }, false);
      box.appendChild(t);
    });
    if (box === tabsEl) {
      var picker = document.createElement('select');
      picker.className = 'console-pages';
      picker.setAttribute('aria-label', 'Panel sayfası');
      pages.forEach(function (p, i) {
        var option = document.createElement('option');
        option.textContent = p.name; option.value = String(i); picker.appendChild(option);
      });
      picker.selectedIndex = current;
      picker.onchange = function () { pick(picker.selectedIndex); };
      box.appendChild(picker);
    }
    var on = box.children[current];
    if (on) box.scrollLeft = on.offsetLeft - (box.clientWidth - on.offsetWidth) / 2;
  }

  function slide(x, animate) {
    deckEl.style.webkitTransition = deckEl.style.transition = animate ? '-webkit-transform .16s ease-out, transform .16s ease-out' : 'none';
    if (animate) deckEl.style.transition = 'transform .16s ease-out';
    deckEl.style.webkitTransform = deckEl.style.transform = x ? 'translate(' + x + 'px,0)' : '';
  }

  // Adapt only the stock Micup sequence. Custom order, sizes and columns use place().
  var pane = 'controls'; // telefonda açık bırakılan bölüm sayfa yenilenince de açık kalır
  function setupConsole(page) {
    deckEl.removeAttribute('data-console');
    deckEl.removeAttribute('data-pane');
    deckEl.removeAttribute('data-split');
    if (page.columns !== 4 || page.buttons.length !== 13 ||
        !window.CSS || !CSS.supports('display', 'grid')) return;
    var expected = ['mic','headphones','camera','share','mic','volume-up','','leave','ses','phone','music','prev','next'];
    if (!page.buttons.every(function (b, i) {
      if (i === 8) return b.widget === 'ses' && b.w === 2 && b.h === 2;
      return !b.widget && !b.pc && (b.w || 1) === 1 && (b.h || 1) === 1 &&
        (b.icon === expected[i] || (i === 5 && b.icon === 'speaker') || (i === 6 && (!b.icon || b.icon === 'globe')));
    })) return;
    deckEl.setAttribute('data-console','yes');
    var areas = ['mic','phones','camera','share','system','sound','launch','leave','mixer','call','effects','prev','next'];
    areas.forEach(function (area, i) {
      var slot = deckEl.children[i];
      slot.style.gridArea = area;
      if (area === 'leave' && !page.buttons[i].hold) slot.firstChild.setAttribute('data-exit','yes');
      slot.setAttribute('data-group', i < 4 ? 'primary' : area === 'mixer' ? 'mixer' : 'shortcut');
      if (i < 4) slot.setAttribute('data-number','0' + (i + 1));
    });
    function heading(name, title) {
      var el = document.createElement('button');
      el.type = 'button'; el.className = 'console-head'; el.style.gridArea = name;
      el.textContent = title;
      el.onclick = function () { selectPane(name); layout(); };
      deckEl.appendChild(el);
      return el;
    }
    var controls = heading('controls','Görüşme'), audio = heading('audio','Ses mikseri');
    function selectPane(name) {
      pane = name;
      deckEl.setAttribute('data-pane', name);
      controls.setAttribute('aria-pressed', name === 'controls');
      audio.setAttribute('aria-pressed', name === 'audio');
    }
    selectPane(pane);
  }

  function show(i, from) {
    var page = deck.pages[i];
    at = i;
    store('deckPage', i); store('deckPageName', page.name);
    deckEl.setAttribute('data-page', page.name);
    deckEl.innerHTML = '';
    painters = {};
    var widgets = [];
    page.buttons.forEach(function (b) { deckEl.appendChild(b.widget ? makeWidget(b, widgets) : makeKey(b)); });
    setupConsole(page);
    applyStates(states);
    layout();
    if (!idle) window.DeckWidgets.use(widgets);
    drawTabs(tabsEl, deck.pages, at, function (n) { if (n !== at) show(n, n > at ? 1 : -1); });
    tabsEl.hidden = deck.pages.length < 2;
    if (!page.buttons.length) {
      var p = document.createElement('p');
      p.className = 'empty';
      p.appendChild(document.createTextNode('Bu sayfa boş. Düzenle\'ye dokunup tuş ekle.'));
      deckEl.appendChild(p);
    }
    if (from) { slide(from * 80, false); deckEl.getBoundingClientRect(); }
    slide(0, !!from);
    if (from) schedule(50);
  }

  // Sayfa yalnızca öndeki program değişince açılır; elle geçilen sayfa o ana kadar yerinde kalır.
  // Bağlı sayfası olmayan programda panel olduğu gibi durur.
  function follow(name) {
    if (name === undefined || name === front || fingers) return;
    front = name;
    if (!name || pinned || !deck || deck.pages[at].name === name) return;
    if (deck.pages[at].buttons.some(function (b) { return b.widget === 'fare'; })) return; // fareyle başka programa tıklayınca fare elden gitmesin
    for (var i = 0; i < deck.pages.length; i++) if (deck.pages[i].name === name) {
      guard = Date.now() + 350; // tam o anda inen parmak yeni sayfadaki tuşa basmasın
      return show(i, i > at ? 1 : -1);
    }
  }

  function drawPin() {
    pinEl.className = pinned ? 'tool cap on' : 'tool cap';
    pinEl.setAttribute('aria-pressed', String(pinned));
  }

  function countFingers(e) { fingers = e.touches.length; }

  function swipeStart(e) {
    if (swipe && swipe.moving) slide(0, true);
    swipe = null;
    if (deck && deck.pages.length > 1 && e.touches.length === 1) swipe = { x: e.touches[0].clientX, y: e.touches[0].clientY, dx: 0, moving: false };
  }
  function swipeMove(e) {
    e.preventDefault();
    if (!swipe) return;
    var dx = e.touches[0].clientX - swipe.x, dy = e.touches[0].clientY - swipe.y;
    if (!swipe.moving && (Math.abs(dx) < 12 || Math.abs(dx) < Math.abs(dy))) return;
    swipe.moving = true;
    swipe.dx = dx;
    var edge = (dx > 0 && at === 0) || (dx < 0 && at === deck.pages.length - 1);
    slide(edge ? dx / 4 : dx, false);
  }
  function swipeEnd() {
    var s = swipe;
    swipe = null;
    if (!s || !s.moving) return;
    var to = at + (s.dx < 0 ? 1 : -1);
    if (deck && Math.abs(s.dx) > 60 && deck.pages[to]) show(to, s.dx < 0 ? 1 : -1); else slide(0, true);
  }

  // Kutular listedeki sırayla, sığdıkları ilk boş yere dizilir. Satır sayısını döndürür.
  function pack(slots, cols) {
    var full = [], rows = 0;
    function free(x, y, w, h) {
      for (var j = y; j < y + h; j++) for (var i = x; i < x + w; i++) if (full[j * cols + i]) return false;
      return true;
    }
    slots.forEach(function (s) {
      var w = Math.min(s.deckW, cols), h = s.deckH, i = 0, x, y;
      for (;; i++) { x = i % cols; y = Math.floor(i / cols); if (x + w <= cols && free(x, y, w, h)) break; }
      for (var j = y; j < y + h; j++) for (var k = x; k < x + w; k++) full[j * cols + k] = true;
      s.deckAt = [x, y, w, h];
      rows = Math.max(rows, y + h);
    });
    return rows;
  }

  // Seçilen sütun sayısı yatay ekran içindir. Dikeyde satır ve sütun yer değiştirir;
  // tuşlar parmakla basılamayacak kadar daralır veya basıklaşırsa sayı kendiliğinden ayarlanır.
  function place(grid, columns) {
    var slots = Array.prototype.filter.call(grid.children, function (s) { return s.deckW; }), W = window.innerWidth, H = grid.clientHeight - 10;
    if (grid === deckEl && grid.hasAttribute('data-console')) {
      var split = grid.clientWidth >= 820 && grid.clientHeight >= 485;
      grid.setAttribute('data-split', split ? 'yes' : 'no');
      var heads = grid.querySelectorAll('.console-head');
      for (var j = 0; j < heads.length; j++) heads[j].disabled = split;
      slots.forEach(function (s) {
        var cw = s.clientWidth, ch = s.clientHeight;
        if (!cw || !ch) return;
        s.setAttribute('data-width', cw < 125 ? 'narrow' : 'regular');
        s.setAttribute('data-height', ch < 98 ? 'short' : ch < 145 ? 'compact' : 'regular');
        s.deckCell = [cw, ch];
        if (s.deckFit) s.deckFit(s.firstChild.clientWidth, s.firstChild.clientHeight);
      });
      return;
    }

    var n = slots.reduce(function (sum, s) { return sum + s.deckW * s.deckH; }, 0), wide = slots.reduce(function (m, s) { return Math.max(m, s.deckW); }, 1);
    if (!n || H < 0) return;
    var cols = Math.max(1, Math.min(columns, n));
    if (window.innerHeight > W) {
      var fits = Math.max(1, Math.floor(W / (W > 600 ? 150 : 90)));
      cols = Math.max(1, Math.min(Math.max(Math.ceil(n / cols), wide), fits));
    }
    var most = Math.max(1, Math.floor(H / 64)), rows = pack(slots, cols);
    while (rows > most && cols < 60 && Math.ceil(n / cols) > 1) rows = pack(slots, ++cols);
    // Aynı ekranda sayfaya göre değişen hücreler için yalnızca içeriği ölçekle.
    var css = window.getComputedStyle(grid), left = parseFloat(css.paddingLeft), top = parseFloat(css.paddingTop);
    var w = (grid.clientWidth - left - parseFloat(css.paddingRight)) / cols, h = (grid.clientHeight - top) / rows;
    slots.forEach(function (s) {
      var a = s.deckAt, x = Math.round(left + a[0] * w), y = Math.round(top + a[1] * h);
      var sw = Math.round(left + (a[0] + a[2]) * w) - x, sh = Math.round(top + (a[1] + a[3]) * h) - y;
      s.style.left = x + 'px'; s.style.top = y + 'px'; s.style.width = sw + 'px'; s.style.height = sh + 'px';
      // Yuvarlanmamış ölçü: 124 ve 125 piksele düşen eş sütunlar aynı görünsün.
      var cw = a[2] * w, ch = a[3] * h;
      s.setAttribute('data-width', cw < 125 ? 'narrow' : 'regular');
      s.setAttribute('data-height', ch < 98 ? 'short' : ch < 145 ? 'compact' : 'regular');
      s.deckCell = [w, h];
      if (s.deckFit) { var inside = s.firstChild; s.deckFit(inside.clientWidth, inside.clientHeight); }
    });
  }

  function letter(b) {
    var l = document.createElement('span');
    l.className = 'letter';
    l.appendChild(document.createTextNode(b.icon || b.label.charAt(0)));
    return l;
  }

  // ---------- Güç tuşları ----------
  var POWER = {
    lock: ['Bilgisayar kilitlensin mi?', 'Kilitliyken buradaki kısayollar çalışmaz. Kilidi bilgisayardan açarsın.', 'Kilitle', 'Bilgisayar kilitlendi'],
    sleep: ['Bilgisayar uyutulsun mu?', 'Buradan uyandıramazsın. Uyandırmak için bilgisayarın yanına gitmen gerekir.', 'Uyut', 'Bilgisayar uyutuluyor'],
    shutdown: ['Bilgisayar kapatılsın mı?', 'Kaydedilmemiş işin varsa Windows kapanmayı durdurup bilgisayarda sorar. Buradan yeniden açamazsın.', 'Kapat', 'Bilgisayar kapatılıyor']
  };
  var confirmEl = document.getElementById('confirm'), confirmTimer = null, confirmAt = 0, confirmDone = null;
  function closeConfirm() { clearTimeout(confirmTimer); confirmEl.hidden = true; confirmDone = null; }
  var STREAM = {
    ac: ['Canlı yayın başlasın mı?', 'OBS, ayarlarında seçili olan hesapta herkese açık yayına başlar.', 'Yayını başlat'],
    kapat: ['Canlı yayın bitsin mi?', 'İzleyenler için yayın kapanır.', 'Yayını bitir']
  };
  function ask(t, done) {
    document.getElementById('confirmTitle').textContent = t[0];
    document.getElementById('confirmText').textContent = t[1];
    document.getElementById('confirmYes').textContent = t[2];
    confirmDone = done;
    confirmAt = Date.now();
    confirmEl.hidden = false;
    clearTimeout(confirmTimer);
    confirmTimer = setTimeout(closeConfirm, 15000); // açık unutulan soru sonradan yanlışlıkla onaylanmasın
  }
  // Soruyu açan dokunuşun kendisi onay sayılmaz.
  confirmEl.addEventListener('click', function (e) {
    if (Date.now() - confirmAt < 500) return;
    var done = confirmDone;
    if (e.target.id === 'confirmYes') { closeConfirm(); if (done) done(); }
    else if (e.target === confirmEl || e.target.id === 'confirmNo') closeConfirm();
  }, false);

  function sized(slot, b) { slot.className = 'slot'; slot.deckW = b.w || 1; slot.deckH = b.h || 1; }

  function makeWidget(b, list) {
    var slot = document.createElement('div'), w = window.DeckWidgets.make(b);
    sized(slot, b);
    slot.appendChild(w.root);
    slot.deckFit = w.fit;
    list.push(w);
    return slot;
  }

  function makeKey(b) {
    var slot = document.createElement('div'), key = document.createElement('button');
    sized(slot, b);
    key.className = 'key';
    key.type = 'button';
    var parts = face(key, b), art = parts.art, label = parts.label;
    slot.appendChild(key);

    var held = false, busy = false, wait = null, base = '', shownIcon = b.icon, shownLabel = b.label, shownValue, last = {}, over = '', overTimer = null;
    function paint(s) {
      last = s;
      var run = b.hold && states[b.hold.id];
      if (run && run.run && run.state === 'active') s = run; // basılı tutunca başlayan sıra sürüyor
      var icon = s.icon || b.icon, text = over || s.label || b.label;
      if (b.audioToggle && !b.problem) {
        var audio = s.state === 'muted' ? 'muted' : s.state === '' ? 'open' : '';
        if (key.getAttribute('data-audio') !== audio) {
          key.setAttribute('data-audio', audio);
          parts.bg.setAttribute('data-status', audio === 'open' ? 'Açık' : audio === 'muted' ? 'Kapalı' : '');
        }
      }
      var next = 'key' + (b.problem ? ' problem' : '') + (s.state ? ' ' + s.state : '');
      if (next !== base) { key.className = key.className.replace(base || 'key', next); base = next; }
      if (b.pc && s.value !== undefined && s.value !== shownValue) {
        shownValue = s.value;
        art.firstChild.firstChild.nodeValue = reading(b.pc, s.value);
        art.lastChild.firstChild.style.width = Math.max(0, Math.min(100, s.value || 0)) + '%';
      }
      if (text !== shownLabel) { label.innerHTML = ''; label.appendChild(document.createTextNode(text)); shownLabel = text; }
      if (icon !== shownIcon && !b.image && ICONS.hasOwnProperty(icon)) {
        art.innerHTML = svg(icon);
        shownIcon = icon;
      }
    }
    paint({});
    painters[b.id] = paint;
    if (b.hold) painters[b.hold.id] = function () { paint(last); };
    // w: yapılacak iş; tuşun kendisi veya basılı tutma işi.
    function press(w, sure, to, exitApproved) {
      if (!exitApproved && key.getAttribute('data-exit') === 'yes' && !w.power && !w.stream) {
        up();
        return ask(['Kanaldan ayrılmak istiyor musun?', 'Micup ayrılma kısayolu çalışacak.', 'Ayrıl'], function () { press(w, sure, to, true); });
      }
      if (w.power && sure !== true) { up(); return ask(POWER[w.power], function () { press(w, true); }); }
      if (w.stream && sure !== true) {
        up();
        var next = (states[w.id] || {}).state === 'live' ? 'kapat' : 'ac';
        return ask(STREAM[next], function () { press(w, true, next); });
      }
      if (w.pc) { up(); return window.DeckPc.open(); }
      if (w.jog) { up(); return window.DeckJog.open(); }
      if (w.page) {
        up();
        for (var i = 0; i < deck.pages.length; i++) if (deck.pages[i].name === w.page) return i === at ? null : show(i, i > at ? 1 : -1);
        return note('"' + w.page + '" adında sayfa yok.');
      }
      if (busy) return;
      busy = true;
      call('POST', '/api/press', { id: w.id, confirm: sure === true, to: to }, function (status, data) {
        busy = false;
        if (status === 200 && w.power) note(POWER[w.power][3]);
        if (status === 200 && data.note) note(data.note);
        if (status === 200 && data.run) mine = { id: w.id, run: data.run, label: w.label };
        if (status === 200) { setOffline(false); if (w.live || data.run) schedule(200); return; }
        up();
        if (status === 0) return setOffline(true);
        if (status === 401) return showPair();
        if (status === 409) return load();
        key.className = base + ' failed';
        setTimeout(function () { key.className = base; }, 700);
        note(w.label + ': ' + (data.error || 'Çalışmadı'));
      });
    }
    function again() { if (held && deckEl.contains(key)) { // tuşlar yenilendiyse basılı kalmasın
      press(b); wait = setTimeout(again, 110); } }
    // Basılı tutma işi başlayınca parmak kalkmadan adı görünür.
    function second() {
      if (!held || !deckEl.contains(key)) return;
      waiting = false; swipe = null;
      over = b.hold.label;
      clearTimeout(overTimer);
      overTimer = setTimeout(function () { over = ''; paint(last); }, 1200);
      paint(last);
      press(b.hold);
    }
    // Birden çok sayfa varken dokunuş kaydırmanın başı olabilir: tuş parmak kalkınca basar.
    // Tekrarlayan tuşlar 200 ms sonra basılı tutma sayılır. Tek sayfada ve farede hemen basar.
    // İkinci işi olan tuş hep parmak kalkınca basar; 450 ms tutulursa ikinci işi yapar.
    var start = null, waiting = false;
    function down(e) {
      e.preventDefault();
      if (held || Date.now() < guard) return;
      held = true;
      key.className = base + ' down';
      waiting = !!b.hold || !!e.touches && deck.pages.length > 1;
      if (!waiting) {
        press(b);
        if (b.repeat) wait = setTimeout(again, 400);
        return;
      }
      start = e.touches ? { x: e.changedTouches[0].clientX, y: e.changedTouches[0].clientY } : null;
      if (b.hold) wait = setTimeout(second, 450);
      else if (b.repeat) wait = setTimeout(function () { waiting = false; swipe = null; again(); }, 200);
    }
    function move(e) {
      if (!held || !waiting) return;
      var t = e.targetTouches[0];
      if (t && Math.abs(t.clientX - start.x) + Math.abs(t.clientY - start.y) > 12) { waiting = false; up(); }
    }
    function up() {
      if (!held) return;
      held = false;
      clearTimeout(wait);
      setTimeout(function () { if (!held && key.className === base + ' down') key.className = base; }, 90);
    }
    function release() {
      var tap = held && waiting;
      waiting = false;
      up();
      gone();
      if (tap) press(b);
    }
    function cancel() { waiting = false; up(); gone(); }
    // Basılı tutma sayfa değiştirdiyse parmağın kalktığını sayfa duyamaz.
    function gone() { if (!deckEl.contains(key)) fingers = 0; }
    key.addEventListener('touchstart', down, false);
    key.addEventListener('touchmove', move, false);
    key.addEventListener('touchend', release, false);
    key.addEventListener('touchcancel', cancel, false);
    key.addEventListener('mousedown', down, false);
    key.addEventListener('mouseup', release, false);
    key.addEventListener('mouseleave', cancel, false);
    key.addEventListener('click', function (e) { if (e.detail === 0) press(b); }, false); // klavye
    key.addEventListener('contextmenu', function (e) { e.preventDefault(); }, false);
    return slot;
  }

  function load() {
    if (loading) return;
    loading = true;
    call('GET', '/api/deck', null, function (status, data) {
      loading = false;
      if (status === 401) return showPair();
      if (status !== 200) return setOffline(true);
      setOffline(false);
      deck = data;
      document.title = data.title;
      setLook(data.look);
      pairEl.hidden = true;
      deckEl.hidden = paused;
      barEl.hidden = paused || !data.canEdit;
      states = data.states || {};
      pinEl.hidden = !data.auto;
      fingers = 0;
      show(remembered(data.pages));
      if (deck.pages[at].buttons.some(function (b) { return b.pc; })) schedule(50);
      follow(data.front);
      if (direct) { direct = false; document.getElementById('editOpen').click(); }
    });
  }

  function applyStates(next) {
    states = next || {};
    // Bu cihazdan başlatılan sıralı iş yarıda kaldıysa, sayfa değişmiş olsa da neden söylenir.
    var s = mine && states[mine.id];
    if (s && s.ended && s.run === mine.run) {
      if (s.error) note(mine.label + ': ' + s.error);
      mine = null;
    } else if (mine && !s) mine = null;
    for (var id in states) if (painters.hasOwnProperty(id)) painters[id](states[id]);
  }

  // OBS tuşu varsa saniyede bir, yoksa 4 saniyede bir yoklanır.
  // Sıcaklık uyarısı her ekranın üstünde durur; bilgisayar soğuyunca kendiliğinden kalkar.
  var alarmEl = document.getElementById('alarm'), alarmText = document.getElementById('alarmText'), alarms = [], quiet = {}, until = {};
  function warn(list) {
    alarms = list.filter(function (a) { return !quiet[a.id] && !(until[a.name] > Date.now()); });
    var text = alarms.map(function (a) { return a.name + (a.temp == null ? '' : ' ' + a.temp + '°'); }).join(', ');
    if (text && alarmText.textContent !== text) alarmText.textContent = text;
    alarmEl.hidden = !alarms.length;
  }
  // Kapatılan uyarı susar. Bilgisayar soğuyup yeniden ısınırsa yeni uyarı gelir, ama en erken 10 dakika sonra.
  function hush() { alarms.forEach(function (a) { quiet[a.id] = true; until[a.name] = Date.now() + 600000; }); warn([]); }
  document.getElementById('alarmOk').addEventListener('click', hush, false);
  document.getElementById('alarmLook').addEventListener('click', function () { hush(); window.DeckPc.open(); }, false);

  function schedule(ms) { clearTimeout(pingTimer); pingTimer = setTimeout(ping, ms); }

  function ping() {
    var live = false;
    if (deck) deck.pages[at].buttons.forEach(function (b) { if (b.live || b.hold && b.hold.stream) live = true; });
    schedule((live || mine || (deck && deck.auto && !pinned)) && !offline ? 1000 : 4000);
    if (!token) return;
    if (!deck) return paused ? null : load();
    if (pinging) return; // yavaş yanıtta istekler üst üste binmesin
    pinging = true;
    call('GET', '/api/ping?page=' + at, null, function (status, data) {
      pinging = false;
      warn(status === 200 ? data.alerts || [] : []);
      if (status === 200 && window.DeckInbox) window.DeckInbox.check(data.inbox);
      if (paused) return;
      if (status === 401) return showPair();
      if (status !== 200) return setOffline(true);
      setOffline(false);
      if (deck && data.app !== deck.app) return window.location.reload();
      if (deck && data.version !== deck.version) return load();
      applyStates(data.states);
      follow(data.front);
    });
  }

  // Kod kutucukları; asıl giriş görünmez kutuda, böylece yapıştırma ve klavye olduğu gibi çalışır.
  function drawDigits() {
    var d = codeEl.value.replace(/\D/g, '').slice(0, 6), box = document.getElementById('digits'), on = document.activeElement === codeEl;
    box.innerHTML = '';
    for (var i = 0; i < 6; i++) {
      var s = document.createElement('span');
      s.className = on && i === Math.min(d.length, 5) ? 'on' : '';
      s.appendChild(document.createTextNode(d.charAt(i)));
      box.appendChild(s);
    }
  }
  ['input', 'focus', 'blur'].forEach(function (t) { codeEl.addEventListener(t, drawDigits, false); });
  codeEl.addEventListener('input', function () { if (codeEl.value.replace(/\D/g, '').length === 6) sendCode(); }, false); // altıncı hanede kendiliğinden
  drawDigits();

  var pairingNow = false;
  function sendCode() {
    if (pairingNow) return;
    if (codeEl.value.replace(/\D/g, '').length !== 6) { codeEl.focus(); return note('Kodun 6 hanesini de gir.'); }
    pairingNow = true;
    call('POST', '/api/pair', { code: codeEl.value }, function (status, data) {
      pairingNow = false;
      if (status !== 200) { codeEl.value = ''; drawDigits(); return note(data.error || 'Bilgisayara ulaşılamıyor.'); }
      token = data.token;
      try { localStorage.setItem('deckToken', token); } catch (err) { note('Safari özel modda: kod her açılışta istenecek.'); }
      codeEl.value = '';
      codeEl.blur();
      window.scrollTo(0, 0);
      load();
    });
  }
  pairEl.addEventListener('submit', function (e) { e.preventDefault(); sendCode(); }, false);
  deckEl.addEventListener('touchstart', swipeStart, false);
  deckEl.addEventListener('touchmove', swipeMove, false);
  deckEl.addEventListener('touchend', swipeEnd, false);
  deckEl.addEventListener('touchcancel', function () { if (swipe && swipe.moving) slide(0, true); swipe = null; }, false);
  ['touchstart', 'touchend', 'touchcancel'].forEach(function (t) { deckEl.addEventListener(t, countFingers, false); });
  pinEl.addEventListener('click', function () {
    pinned = !pinned;
    store('deckPinned', pinned ? '1' : '0');
    drawPin();
    if (!pinned) front = null; // öndeki programın sayfasına hemen geç
    schedule(50);
    note(pinned ? 'Sayfa sabitlendi, programa göre değişmez.' : 'Sayfa öndeki programa göre değişir.');
  }, false);
  drawPin();
  window.addEventListener('resize', layout, false);
  window.addEventListener('orientationchange', function () { setTimeout(layout, 300); }, false);
  // edit.js bu ortak parçaları kullanır.
  window.DeckPanel = {
    kind: kind, ready: function () { return !!deck && !paused; },
    // Bekleme ekranı açıkken sayfadaki widget'lar bilgi sormaz; kapanınca sayfa yeniden kurulur.
    idle: function (on) { idle = on; if (!on && deck && !paused) show(at); else if (!on) window.DeckWidgets.use([]); },
    page: function () { return at; }, drawTabs: drawTabs,
    remember: function (i, name) { store('deckPage', i); store('deckPageName', name); },
    call: call, note: note, place: place, setLook: setLook, look: function () { return look; }, colors: COLORS, sized: sized, icons: ICONS, face: face, sample: sample, reading: reading, metricColor: metricColor, hsl: hsl, pale: pale, gray: GRAY, showPair: showPair,
    pause: function (on) {
      paused = on;
      window.DeckWidgets.use([]);
      deckEl.hidden = barEl.hidden = on;
      if (!on) { deck = null; load(); }
    }
  };
  // Diğer dosyalar da yüklenince başlar.
  document.addEventListener('DOMContentLoaded', function () { if (document.getElementById('masa')) return; schedule(4000); if (token) load(); else showPair(); }, false);
})();

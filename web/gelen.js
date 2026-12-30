// Bilgisayardan gelenler: yeni yazı veya dosya gelince haber verir, listesini gösterir. ES5.
(function () {
  'use strict';
  var P = window.DeckPanel, el = window.DeckWidgets.el;
  var box = document.getElementById('gelen'), list = document.getElementById('gelenList'), news = document.getElementById('haber'), newsText = document.getElementById('haberText');
  var newest = 0, asked = 0, seen = 0, open = false, shown = null;
  try { seen = Number(localStorage.getItem('deckGelen')) || 0; } catch (e) {}

  function mark() { seen = Math.max(seen, newest); news.hidden = true; try { localStorage.setItem('deckGelen', seen); } catch (e) {} }
  function size(n) { return n < 1048576 ? Math.max(1, Math.round(n / 1024)) + ' KB' : (n / 1048576).toFixed(n < 10485760 ? 1 : 0).replace('.', ',') + ' MB'; }
  function ago(s) { return s < 60 ? 'az önce' : s < 3600 ? Math.floor(s / 60) + ' dk önce' : Math.floor(s / 3600) + ' saat önce'; }
  function fail(status, d) { if (status === 401) P.showPair(); else P.note(d.error || 'Bilgisayara ulaşılamıyor.'); }

  // Şifresiz bağlantıda tarayıcının yeni pano yöntemi kapalıdır; eskisi her cihazda çalışır.
  function copy(text) {
    var t = el('textarea'), done = false, r, s;
    t.value = text; t.readOnly = true; t.className = 'ghost'; t.contentEditable = 'true';
    document.body.appendChild(t);
    r = document.createRange(); r.selectNodeContents(t);
    s = window.getSelection(); s.removeAllRanges(); s.addRange(r);
    t.focus(); t.setSelectionRange(0, text.length);
    try { done = document.execCommand('copy'); } catch (e) {}
    t.blur(); s.removeAllRanges(); document.body.removeChild(t);
    P.note(done ? 'Kopyalandı' : 'Kopyalanamadı. Yazıya basılı tutup kopyala.');
  }
  function link(text, url, cls) { var a = el('a', 'go ' + (cls || ''), text); a.href = url; a.target = '_blank'; a.rel = 'noopener noreferrer'; return a; }

  function card(i) {
    var c = el('div', 'came'), acts = el('div', 'row'), b, m, img;
    if (i.text != null) {
      c.appendChild(el('p', 'said', i.text));
      b = el('button', 'go main', 'Kopyala'); b.addEventListener('click', function () { copy(i.text); }, false); acts.appendChild(b);
      m = i.text.match(/(^|\s)(https?:\/\/[^\s"<>]+|www\.[^\s"<>]+)/i);
      if (m) { m = m[2].replace(/[.,;:!?)]+$/, ''); acts.appendChild(link('Bağlantıyı aç', /^www/i.test(m) ? 'http://' + m : m)); }
    } else {
      if (i.image) {
        img = el('img'); img.alt = i.name; img.src = i.url + '?goster';
        img.onerror = function () { if (img.parentNode) c.removeChild(img); if (tip) c.removeChild(tip); };
        c.appendChild(img);
        var tip = el('p', 'soft', 'Fotoğraflara kaydetmek için görsele basılı tut.');
      }
      c.appendChild(el('p', 'said', i.name));
      if (tip) c.appendChild(tip);
      acts.appendChild(link('İndir (' + size(i.size) + ')', i.url, 'main'));
    }
    b = el('button', 'go', 'Sil');
    b.addEventListener('click', function () { P.call('POST', '/api/gelen', { remove: i.n }, function (status, d) { if (status === 200) load(); else fail(status, d); }); }, false);
    acts.appendChild(b); acts.appendChild(el('span', 'soft', ago(i.ago)));
    c.appendChild(acts);
    return c;
  }

  function load() {
    P.call('GET', '/api/gelen', null, function (status, d) {
      if (status !== 200) return open ? fail(status, d) : null;
      var items = d.items || [], key = items.map(function (i) { return i.n; }).join();
      if (items[0]) newest = Math.max(newest, items[0].n);
      if (open) {
        mark();
        if (key === shown) return;
        shown = key; list.innerHTML = '';
        if (!items.length) list.appendChild(el('p', 'soft', 'Henüz bir şey gelmedi. Bilgisayarda saatin yanındaki PanDeck simgesine sağ tıkla, "Telefona gönder"i seç.'));
        items.forEach(function (i) { list.appendChild(card(i)); });
        return;
      }
      var fresh = items.filter(function (i) { return i.n > seen; });
      if (!fresh.length) { news.hidden = true; return; }
      newsText.textContent = (fresh[0].name || fresh[0].text).slice(0, 80) + (fresh.length > 1 ? ' ve ' + (fresh.length - 1) + ' tane daha' : '');
      news.hidden = false;
    });
  }
  // Panelin düzenli yoklamasından gelir; liste yalnızca yeni bir şey varsa istenir.
  function check(n) {
    if (n === undefined || n === asked) return;
    asked = newest = n;
    if (open || n > seen || !news.hidden) load(); // bilgisayardan kaldırılan da buradan kalkar
  }
  function show() { if (window.DeckIdle) window.DeckIdle.close(); open = true; shown = null; list.innerHTML = ''; box.hidden = false; box.scrollTop = 0; mark(); load(); }
  function close() { open = false; box.hidden = true; news.hidden = true; list.innerHTML = ''; }

  document.getElementById('gelenClose').addEventListener('click', close, false);
  document.getElementById('haberOpen').addEventListener('click', show, false);
  document.getElementById('haberOk').addEventListener('click', mark, false);
  window.DeckInbox = { check: check, open: show, close: close };
})();

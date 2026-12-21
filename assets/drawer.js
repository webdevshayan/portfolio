/* drawer.js — right-side slide-in menu behavior (vanilla, no deps) */
(function () {
  var d = document;
  var drawer = d.getElementById('siteDrawer');
  var overlay = d.getElementById('drawerOverlay');
  if (!drawer || !overlay) return;
  var burgers = [].slice.call(d.querySelectorAll('.burger-btn'));
  var closeBtn = drawer.querySelector('.drawer__close');
  var lastFocus = null;

  function setOpen(open, src) {
    drawer.classList.toggle('open', open);
    overlay.classList.toggle('open', open);
    d.documentElement.classList.toggle('drawer-lock', open);
    drawer.setAttribute('aria-hidden', String(!open));
    burgers.forEach(function (b) { b.setAttribute('aria-expanded', String(open)); });
    if (open) {
      lastFocus = src || d.activeElement;
      if (closeBtn) closeBtn.focus();
    } else if (lastFocus && lastFocus.focus) {
      lastFocus.focus();
    }
  }

  burgers.forEach(function (b) {
    b.addEventListener('click', function () { setOpen(true, b); });
  });
  if (closeBtn) closeBtn.addEventListener('click', function () { setOpen(false); });
  overlay.addEventListener('click', function () { setOpen(false); });
  d.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && drawer.classList.contains('open')) setOpen(false);
  });
  drawer.addEventListener('click', function (e) {
    if (e.target.closest('a')) setOpen(false);
  });
})();

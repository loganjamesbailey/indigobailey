(function () {
  "use strict";

  var nav = document.querySelector("[data-nav]");
  if (!nav) {
    return;
  }

  var raw = nav.getAttribute("data-scroll-threshold");
  var threshold = raw === null ? Number.NaN : Number(raw);

  function syncScroll() {
    if (!Number.isFinite(threshold)) {
      return;
    }
    nav.classList.toggle("is-scrolled", window.scrollY > threshold);
  }

  syncScroll();
  window.addEventListener("scroll", syncScroll, { passive: true });

  var toggle = nav.querySelector("[data-nav-toggle]");
  var menu = document.querySelector("[data-nav-menu]");
  if (!toggle || !menu) {
    return;
  }

  function setOpen(open) {
    toggle.setAttribute("aria-expanded", open ? "true" : "false");
    if (open) {
      menu.removeAttribute("hidden");
    } else {
      menu.setAttribute("hidden", "");
    }
    document.body.classList.toggle("nav-open", open);
  }

  toggle.addEventListener("click", function () {
    setOpen(toggle.getAttribute("aria-expanded") !== "true");
  });

  menu.addEventListener("click", function (event) {
    var target = event.target;
    if (target && target.closest && target.closest("a")) {
      setOpen(false);
    }
  });
})();

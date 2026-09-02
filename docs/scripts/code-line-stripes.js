/**
 * Aligns the full-bleed code-block zebra stripes with real rendered lines.
 *
 * The CSS uses CSS variables (`--code-line-height`, `--code-padding-top`)
 * for the stripe geometry; this script measures the actual rendered line
 * height and top padding, then sets those variables so the stripes align
 * exactly with the first line and each subsequent line.
 */
(function () {
  function apply() {
    document.querySelectorAll('.markdown-section pre').forEach(function (pre) {
      var code = pre.querySelector('code');
      if (!code) return;

      var cs = getComputedStyle(code);
      var ps = getComputedStyle(pre);

      // Same measurement math as docsify-plugin-line-highlight.js:
      // line-height from the code, and the first line starts after the
      // pre's top padding plus the code's own top padding (the gradient is
      // positioned in the pre's padding box, so border is not included).
      var lh = parseFloat(cs.lineHeight);
      if (!lh || !isFinite(lh)) {
        lh = (parseFloat(cs.fontSize) || 15) * 1.5;
      }

      var prePadTop = parseFloat(ps.paddingTop) || 0;
      var codePadTop = parseFloat(cs.paddingTop) || 0;
      var firstLineTop = prePadTop + codePadTop;

      pre.style.setProperty('--code-line-height', lh + 'px');
      pre.style.setProperty('--code-padding-top', firstLineTop + 'px');
    });
  }

  if (window.$docsify && Array.isArray(window.$docsify.plugins)) {
    window.$docsify.plugins.push(function (hook) {
      hook.doneEach(function () {
        setTimeout(apply, 0);
      });
    });
  } else if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', apply);
  } else {
    apply();
  }
})();

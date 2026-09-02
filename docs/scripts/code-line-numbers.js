/**
 * Code block line numbers + hidden-line handling + small toolbar.
 *
 * Responsibilities:
 * - Wrap normal code blocks into per-line `.code-line` rows.
 * - Number rows (diff deleted rows and `@@@` hidden rows are not numbered).
 * - Render `@@@` hidden rows with the prefix stripped and a `#` sign; they
 *   are hidden unless the toolbar toggle is on.
 * - Add a copy button (skips diff deletions and hidden rows unless visible)
 *   and a "show hidden lines" toggle.
 *
 * Must run after docsify-plugin-diff and docsify-plugin-line-highlight.
 */
(function () {
  function el(tag, cls, text) {
    var node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function makeGutter(sign, num) {
    var frag = document.createDocumentFragment();
    frag.appendChild(el('span', 'code-sign', sign || ''));
    frag.appendChild(el('span', 'code-ln', num === null || num === undefined ? '' : String(num)));
    return frag;
  }

  function isHiddenText(text) {
    return text.indexOf('@@@') === 0;
  }

  function stripHiddenPrefix(text) {
    return text.replace(/^@@@\s?/, '');
  }

  function numberDiff(pre) {
    var n = 0;
    pre.querySelectorAll('.diff-line').forEach(function (line) {
      if (line.querySelector('.code-ln')) return;

      var raw = line.textContent;
      var hidden = isHiddenText(raw);

      if (hidden) {
        var hiddenText = stripHiddenPrefix(raw);
        line.classList.add('code-hidden');
        line.innerHTML = '';
        line.appendChild(makeGutter('#', null));
        line.appendChild(document.createTextNode(hiddenText));
        return;
      }

      var isDel = line.classList.contains('diff-del');
      var isAdd = line.classList.contains('diff-add');
      if (!isDel) n += 1;
      line.insertBefore(
        makeGutter(isDel ? '-' : isAdd ? '+' : '', isDel ? null : n),
        line.firstChild
      );
    });
    pre.classList.add('code-line-numbered');
  }

  function numberNormal(pre) {
    var code = pre.querySelector('code');
    if (!code) return;

    var text = code.textContent.replace(/\r\n?/g, '\n');
    var textLines = text.split('\n');
    var htmlLines = code.innerHTML.split('\n');
    if (textLines.length && textLines[textLines.length - 1] === '') {
      textLines.pop();
    }
    if (htmlLines.length && htmlLines[htmlLines.length - 1].trim() === '') {
      htmlLines.pop();
    }

    code.innerHTML = '';
    var n = 0;
    textLines.forEach(function (raw, i) {
      var row = el('span', 'code-line');
      var hidden = isHiddenText(raw);

      if (hidden) {
        row.classList.add('code-hidden');
        row.appendChild(makeGutter('#', null));
        row.appendChild(document.createTextNode(stripHiddenPrefix(raw)));
      } else {
        n += 1;
        row.appendChild(makeGutter('', n));
        var content = el('span');
        content.innerHTML = htmlLines[i] || '';
        row.appendChild(content);
      }
      code.appendChild(row);
    });

    pre.classList.add('code-line-numbered');
  }

  function hasHidden(pre) {
    return !!pre.querySelector('.code-hidden');
  }

  function copyCode(pre) {
    var rows = pre.querySelectorAll('.code-line, .diff-line');
    var lines = [];
    rows.forEach(function (row) {
      if (row.classList.contains('diff-del')) return;
      if (row.classList.contains('code-hidden') && !pre.classList.contains('show-hidden')) return;

      var clone = row.cloneNode(true);
      clone.querySelectorAll('.code-sign, .code-ln').forEach(function (g) {
        g.remove();
      });
      var t = clone.textContent.replace(/\n+$/, '');
      lines.push(t);
    });
    var text = lines.join('\n') + (lines.length ? '\n' : '');

    function done() {}
    function fallback() {
      var ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand('copy'); } catch (e) {}
      document.body.removeChild(ta);
      done();
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, fallback);
    } else {
      fallback();
    }
  }

  function addToolbar(pre) {
    if (pre.querySelector('.code-block-toolbar')) return;

    var bar = el('div', 'code-block-toolbar');

    var copyBtn = el('button', 'code-tool-btn', '');
    copyBtn.title = 'Copy code';
    copyBtn.innerHTML =
      '<svg viewBox="0 0 24 24"><path d="M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z"/></svg>';
    copyBtn.addEventListener('click', function () { copyCode(pre); });
    bar.appendChild(copyBtn);

    if (hasHidden(pre)) {
      var toggleBtn = el('button', 'code-tool-btn code-hidden-toggle', '');
      toggleBtn.title = 'Show hidden lines';
      toggleBtn.innerHTML =
        '<svg viewBox="0 0 24 24"><path d="M12 4.5C7 4.5 2.7 7.6 1 12c1.7 4.4 6 7.5 11 7.5s9.3-3.1 11-7.5c-1.7-4.4-6-7.5-11-7.5zm0 12.5c-2.8 0-5-2.2-5-5s2.2-5 5-5 5 2.2 5 5-2.2 5-5 5zm0-8c-1.7 0-3 1.3-3 3s1.3 3 3 3 3-1.3 3-3-1.3-3-3-3z"/></svg>';
      toggleBtn.addEventListener('click', function () {
        var on = pre.classList.toggle('show-hidden');
        toggleBtn.title = on ? 'Hide hidden lines' : 'Show hidden lines';
      });
      bar.appendChild(toggleBtn);
    }

    pre.appendChild(bar);
  }

  function numberBlock(pre) {
    if (pre.__lineNumbersDone) return;
    pre.__lineNumbersDone = true;

    if (pre.classList.contains('shell-sim')) return;

    if (pre.classList.contains('diff-block')) {
      numberDiff(pre);
    } else {
      numberNormal(pre);
    }
    addToolbar(pre);
  }

  function apply() {
    document.querySelectorAll('.markdown-section pre').forEach(numberBlock);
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

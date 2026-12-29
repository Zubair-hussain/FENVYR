// Parses JavaScript and TypeScript files. Nothing in them is ever executed:
// compileFunction and SourceTextModule only compile, and are never run.
const vm = require('vm'), fs = require('fs'), mod = require('module');
const files = fs.readFileSync(0, 'utf8').split('\n').filter(Boolean);
for (const file of files) {
  let src;
  try { src = fs.readFileSync(file, 'utf8'); } catch { continue; }
  if (src.startsWith('#!')) src = '//' + src.slice(2);
  let where = file;
  try {
    if (/\.[mc]?ts$/.test(file)) {
      if (/\.d\.[mc]?ts$/.test(file) || !mod.stripTypeScriptTypes) continue;
      try { src = mod.stripTypeScriptTypes(src, { mode: 'strip' }); }
      catch (e) {
        if (e.code === 'ERR_UNSUPPORTED_TYPESCRIPT_SYNTAX') continue;
        throw e;
      }
    }
    const esm = /\.m[jt]s$/.test(file) || (!/\.c[jt]s$/.test(file) && /^\s*(import\s*[\w{*'"]|export\s)/m.test(src));
    if (esm) new vm.SourceTextModule(src, { identifier: where });
    else vm.compileFunction(src, ['exports', 'require', 'module', '__filename', '__dirname'], { filename: where });
  } catch (e) {
    const stack = String(e.stack || '');
    let line = 1, col = 1;
    const at = stack.indexOf(where + ':');
    if (at >= 0) line = parseInt(stack.slice(at + where.length + 1), 10) || 1;
    const m = /:(\d+)(?::(\d+))?\s*$/m.exec(stack.split('\n')[0] || '');
    if (at < 0 && m) { line = +m[1]; col = +(m[2] || 1); }
    const caret = stack.split('\n').find(l => /^\s*\^+\s*$/.test(l));
    if (caret) col = caret.indexOf('^') + 1;
    console.log(JSON.stringify({ file, line, col, message: String(e.message).split('\n').find(Boolean) || 'syntax error' }));
  }
}

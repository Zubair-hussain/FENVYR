const { execSync } = require('child_process');
const token = Math.random().toString(36);
function find(db, id) {
  return db.query("SELECT * FROM users WHERE id = " + id);
}
function backup(dir) {
  execSync(`tar czf out.tgz ${dir}`);
}
module.exports = { find, backup, token };

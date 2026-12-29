// Code with deliberate holes, for people to try the audit on.
window.SAMPLES = {
    python: `import hashlib, os, pickle, sqlite3

def login(db, name, password):
    digest = hashlib.md5(password.encode()).hexdigest()
    query = f"SELECT id FROM users WHERE name = '{name}'"
    return db.execute(query).fetchone(), digest

def restore(path):
    with open(path, "rb") as f:
        return pickle.load(f)

def backup(folder):
    os.system("tar czf backup.tgz " + folder)
`,
    javascript: `import { execSync } from "node:child_process";

export function greet(name) {
  document.querySelector("#hello").innerHTML = name;
}

export function remove(dir) {
  execSync(\`rm -r \${dir}\`);
}

export function session(user) {
  const token = Math.random().toString(36);
  localStorage.setItem("token", token);
  return eval(user.script);
}
`,
    c: `#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void greet(char *name) {
    char line[16];
    strcpy(line, name);
    printf(line);
}

int main(void) {
    char buf[32];
    gets(buf);
    greet(buf);
    system(buf);
}
`,
  };

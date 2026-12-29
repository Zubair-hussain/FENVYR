const assert = require('node:assert');
const { total, label } = require('./price.js');

assert.strictEqual(total([{ price: 2 }, { price: 3 }]), 5);
assert.strictEqual(label(5), '$5.00');
console.log('ok');

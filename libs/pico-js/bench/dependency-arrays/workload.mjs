import { performance } from 'node:perf_hooks';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';

const [file, mode, scenario] = process.argv.slice(2);
const p = await import(pathToFileURL(file));
p.scheduler.schedule = () => {};
const source = p.createSourceNode;
const inline = mode === 'inline';
const read = p.readDerivedOutsideComputation;

function fixed(width) {
  const inputs = Array.from({ length: width }, () => source(0));
  const node = inline
    ? p.createDerivedNode((c) => {
        let sum = 0;
        for (const input of inputs) sum += p.readSource(c, input);
        return sum;
      })
    : p.createDerivedNode({ reads: inputs }, (values) => {
        let sum = 0;
        for (const v of values) sum += v;
        return sum;
      });
  p.retainDerivedNode(node);
  return (i) => {
    p.writeSource(inputs[0], i);
    return read(node);
  };
}

function chain(depth) {
  const s = source(0);
  let node = inline
    ? p.createDerivedNode((c) => p.readSource(c, s))
    : p.createDerivedNode({ reads: [s] }, ([x]) => x);
  for (let i = 0; i < depth; i++) {
    const input = node;
    node = inline
      ? p.createDerivedNode((c) => p.readDerived(c, input) + 1)
      : p.createDerivedNode({ reads: [input] }, ([x]) => x + 1);
  }
  p.retainDerivedNode(node);
  return (i) => {
    p.writeSource(s, i);
    return read(node) - depth;
  };
}

function conditional() {
  const selected = source(true),
    left = source(0),
    right = source(0);
  const n = inline
    ? p.createDerivedNode((c) =>
        p.readSource(c, p.readSource(c, selected) === true ? left : right),
      )
    : p.createDerivedNode(
        { reads: [selected], mayRead: [left, right] },
        ([pick], read) => read(pick === true ? left : right),
      );
  p.retainDerivedNode(n);
  return (i) => {
    const pick = (i & 15) < 8;
    p.startWriteBatch();
    p.writeSource(selected, pick);
    p.writeSource(pick ? left : right, i);
    p.endWriteBatch();
    return read(n);
  };
}

function fanout() {
  const s = source(0);
  const projection = inline
    ? p.createDerivedNode((c) => Math.floor(p.readSource(c, s) / 20))
    : p.createDerivedNode({ reads: [s] }, ([x]) => Math.floor(x / 20));
  let notifications = 0;
  for (let j = 0; j < 100; j++) {
    const n = inline
      ? p.createDerivedNode((c) => p.readDerived(c, projection) + j)
      : p.createDerivedNode({ reads: [projection] }, ([x]) => x + j);
    p.retainDerivedNode(n, () => {
      notifications++;
    });
  }
  return (i) => {
    p.writeSource(s, i);
    return notifications;
  };
}

const [kind, width] = scenario.split('-');
const make = { fixed, chain, conditional, fanout }[kind];
const iterations = kind === 'fanout' ? 6000 : kind === 'chain' ? 5000 : 50000;
const samples = [];
for (let round = 0; round < 9; round++) {
  const run = make(Number(width));
  let checksum = 0;
  const t = performance.now();
  for (let i = 1; i <= iterations; i++) checksum += run(i);
  const elapsed = ((performance.now() - t) * 1e6) / iterations;
  const expected =
    kind === 'fanout'
      ? Array.from(
          { length: iterations },
          (_, i) => Math.floor((i + 1) / 20) * 100,
        ).reduce((a, b) => a + b, 0)
      : (iterations * (iterations + 1)) / 2;
  assert.equal(checksum, expected);
  if (round >= 4) samples.push(elapsed);
}
console.log(JSON.stringify(samples.sort((a, b) => a - b)[2]));

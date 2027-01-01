import { performance } from "node:perf_hooks";

const MOD = 1_000_000_007;

function fibRecursive(n) {
  if (n < 2) return n;
  return fibRecursive(n - 1) + fibRecursive(n - 2);
}

function sumLoop(n) {
  let acc = 0;
  for (let i = 0; i < n; i++) {
    acc = (acc + i * 3 + 1) % MOD;
  }
  return acc;
}

function buildExpr(depth, seed) {
  if (depth <= 0) return { tag: "lit", v: (seed % 7) + 1 };
  const r = depth % 3;
  if (r === 0) {
    return {
      tag: "add",
      a: buildExpr(depth - 1, seed * 2 + 1),
      b: buildExpr(depth - 1, seed * 2 + 2),
    };
  }
  if (r === 1) {
    return {
      tag: "inc",
      a: {
        tag: "add",
        a: buildExpr(depth - 1, seed * 2 + 1),
        b: buildExpr(depth - 1, seed * 2 + 3),
      },
    };
  }
  return {
    tag: "mul",
    a: buildExpr(depth - 1, seed * 2 + 1),
    b: { tag: "lit", v: (seed % 3) + 1 },
  };
}

function evalExpr(e) {
  switch (e.tag) {
    case "lit":
      return e.v;
    case "add":
      return (evalExpr(e.a) + evalExpr(e.b)) % MOD;
    case "mul":
      return (evalExpr(e.a) * evalExpr(e.b)) % MOD;
    case "inc":
      return (evalExpr(e.a) + 1) % MOD;
  }
}

function adtEval(depth) {
  return evalExpr(buildExpr(depth, 1));
}

function stepParticle(p, i) {
  return {
    x: (p.x + p.vx + i) % MOD,
    y: (p.y + p.vy + i * 2) % MOD,
    z: (p.z + p.vz + i * 3) % MOD,
    vx: (p.vx + 1) % 97,
    vy: (p.vy + 3) % 89,
    vz: (p.vz + 5) % 83,
  };
}

function structUpdate(n) {
  let p = { x: 1, y: 2, z: 3, vx: 4, vy: 5, vz: 6 };
  for (let i = 0; i < n; i++) {
    p = stepParticle(p, i);
  }
  return (p.x + p.y + p.z) % MOD;
}

function listPipeline(n) {
  const xs = [];
  for (let i = 0; i < n; i++) xs.push(i);
  const evens = xs.filter((x) => x % 2 === 0);
  const mapped = evens.map((x) => x * 3 + 1);
  return mapped.reduce((acc, x) => (acc + x) % MOD, 0);
}

function mapAggregate(n) {
  const table = new Map();
  for (let i = 0; i < n; i++) {
    const k = (i * 17) % 256;
    const prev = table.get(k) ?? 0;
    table.set(k, (prev + i + 1) % MOD);
  }
  let total = 0;
  for (let k = 0; k < 256; k++) {
    total = (total + (table.get(k) ?? 0)) % MOD;
  }
  return total;
}

function mapLarge(n, buckets) {
  const table = new Map();
  for (let i = 0; i < n; i++) {
    const k = (i * 4099) % buckets;
    const prev = table.get(k) ?? 0;
    table.set(k, (prev + i + 1) % MOD);
  }
  let total = 0;
  for (let k = 0; k < buckets; k++) {
    total = (total + (table.get(k) ?? 0)) % MOD;
  }
  return total;
}

function buildTree(depth) {
  if (depth <= 0) return null;
  return { left: buildTree(depth - 1), right: buildTree(depth - 1) };
}

function checkTree(node) {
  if (node === null) return 1;
  return 1 + checkTree(node.left) + checkTree(node.right);
}

function binaryTrees(maxDepth) {
  const minDepth = 4;
  const stretchCheck = checkTree(buildTree(maxDepth + 1));
  const longLived = buildTree(maxDepth);
  let total = 0;
  for (let d = minDepth; d <= maxDepth; d += 2) {
    const iterations = 1 << (maxDepth - d + minDepth);
    let check = 0;
    for (let i = 0; i < iterations; i++) {
      check += checkTree(buildTree(d));
    }
    total += check;
  }
  return stretchCheck + total + checkTree(longLived);
}

function nbody(steps) {
  const PI = 3.141592653589793;
  const SOLAR_MASS = 4.0 * PI * PI;
  const DAYS_PER_YEAR = 365.24;
  const bodies = [
    { x: 0, y: 0, z: 0, vx: 0, vy: 0, vz: 0, mass: SOLAR_MASS },
    {
      x: 4.8414314424647209e0,
      y: -1.16032004402742839e0,
      z: -1.03622044471123109e-1,
      vx: 1.66007664274403694e-3 * DAYS_PER_YEAR,
      vy: 7.69901118419740425e-3 * DAYS_PER_YEAR,
      vz: -6.90460016972063023e-5 * DAYS_PER_YEAR,
      mass: 9.54791938424326609e-4 * SOLAR_MASS,
    },
    {
      x: 8.34336671824457987e0,
      y: 4.12479856412430479e0,
      z: -4.03523417114321381e-1,
      vx: -2.76742510726862411e-3 * DAYS_PER_YEAR,
      vy: 4.99852801234917238e-3 * DAYS_PER_YEAR,
      vz: 2.30417297573763929e-5 * DAYS_PER_YEAR,
      mass: 2.85885980666130812e-4 * SOLAR_MASS,
    },
    {
      x: 1.2894369562139131e1,
      y: -1.51111514016986312e1,
      z: -2.23307578892655734e-1,
      vx: 2.96460137564761618e-3 * DAYS_PER_YEAR,
      vy: 2.3784717395948095e-3 * DAYS_PER_YEAR,
      vz: -2.96589568540237556e-5 * DAYS_PER_YEAR,
      mass: 4.36624404335156298e-5 * SOLAR_MASS,
    },
    {
      x: 1.53796971148509165e1,
      y: -2.59193146099879641e1,
      z: 1.79258772950371181e-1,
      vx: 2.68067772490389322e-3 * DAYS_PER_YEAR,
      vy: 1.62824170038242295e-3 * DAYS_PER_YEAR,
      vz: -9.5159225451971587e-5 * DAYS_PER_YEAR,
      mass: 5.15138902046611451e-5 * SOLAR_MASS,
    },
  ];
  let px = 0;
  let py = 0;
  let pz = 0;
  for (let i = 0; i < 5; i++) {
    px += bodies[i].vx * bodies[i].mass;
    py += bodies[i].vy * bodies[i].mass;
    pz += bodies[i].vz * bodies[i].mass;
  }
  bodies[0].vx = -px / SOLAR_MASS;
  bodies[0].vy = -py / SOLAR_MASS;
  bodies[0].vz = -pz / SOLAR_MASS;

  const dt = 0.01;
  for (let step = 0; step < steps; step++) {
    for (let i = 0; i < 5; i++) {
      const bi = bodies[i];
      for (let j = i + 1; j < 5; j++) {
        const bj = bodies[j];
        const dx = bi.x - bj.x;
        const dy = bi.y - bj.y;
        const dz = bi.z - bj.z;
        const dsq = dx * dx + dy * dy + dz * dz;
        const mag = dt / (dsq * Math.sqrt(dsq));
        bi.vx -= dx * bj.mass * mag;
        bi.vy -= dy * bj.mass * mag;
        bi.vz -= dz * bj.mass * mag;
        bj.vx += dx * bi.mass * mag;
        bj.vy += dy * bi.mass * mag;
        bj.vz += dz * bi.mass * mag;
      }
    }
    for (let i = 0; i < 5; i++) {
      const b = bodies[i];
      b.x += dt * b.vx;
      b.y += dt * b.vy;
      b.z += dt * b.vz;
    }
  }
  let e = 0;
  for (let i = 0; i < 5; i++) {
    const bi = bodies[i];
    e += 0.5 * bi.mass * (bi.vx * bi.vx + bi.vy * bi.vy + bi.vz * bi.vz);
    for (let j = i + 1; j < 5; j++) {
      const bj = bodies[j];
      const dx = bi.x - bj.x;
      const dy = bi.y - bj.y;
      const dz = bi.z - bj.z;
      e -= (bi.mass * bj.mass) / Math.sqrt(dx * dx + dy * dy + dz * dz);
    }
  }
  return Math.floor(e * 1e9);
}

function evalA(i, j) {
  const ij = i + j;
  return 1.0 / ((ij * (ij + 1)) / 2 + i + 1);
}

function evalATimesU(n, u) {
  const v = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    let sum = 0;
    for (let j = 0; j < n; j++) sum += evalA(i, j) * u[j];
    v[i] = sum;
  }
  return v;
}

function evalAtTimesU(n, u) {
  const v = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    let sum = 0;
    for (let j = 0; j < n; j++) sum += evalA(j, i) * u[j];
    v[i] = sum;
  }
  return v;
}

function spectralNorm(n) {
  let u = new Float64Array(n).fill(1.0);
  let v = new Float64Array(n);
  for (let iter = 0; iter < 10; iter++) {
    v = evalAtTimesU(n, evalATimesU(n, u));
    u = evalAtTimesU(n, evalATimesU(n, v));
  }
  let vBv = 0;
  let vv = 0;
  for (let i = 0; i < n; i++) {
    vBv += u[i] * v[i];
    vv += v[i] * v[i];
  }
  return Math.floor(Math.sqrt(vBv / vv) * 1e9);
}

function fannkuch(n) {
  const perm = new Int32Array(n);
  const perm1 = new Int32Array(n);
  const count = new Int32Array(n);
  for (let i = 0; i < n; i++) perm1[i] = i;
  let maxFlips = 0;
  let checksum = 0;
  let permCount = 0;
  let r = n;
  while (true) {
    while (r !== 1) {
      count[r - 1] = r;
      r--;
    }
    for (let i = 0; i < n; i++) perm[i] = perm1[i];
    let flips = 0;
    while (true) {
      const k = perm[0];
      if (k === 0) break;
      const k2 = (k + 1) >> 1;
      for (let i = 0; i < k2; i++) {
        const tmp = perm[i];
        perm[i] = perm[k - i];
        perm[k - i] = tmp;
      }
      flips++;
    }
    if (flips > maxFlips) maxFlips = flips;
    if (permCount % 2 === 0) checksum += flips;
    else checksum -= flips;
    while (true) {
      if (r === n) return checksum * 1000 + maxFlips;
      const perm0 = perm1[0];
      for (let i = 0; i < r; i++) perm1[i] = perm1[i + 1];
      perm1[r] = perm0;
      count[r]--;
      if (count[r] > 0) break;
      r++;
    }
    permCount++;
  }
}

function queens(n) {
  const freeRows = new Uint8Array(n).fill(1);
  const freeMaxs = new Uint8Array(2 * n).fill(1);
  const freeMins = new Uint8Array(2 * n).fill(1);
  function place(c) {
    if (c === n) return 1;
    let total = 0;
    for (let r = 0; r < n; r++) {
      const d1 = c + r;
      const d2 = c + n - 1 - r;
      if (freeRows[r] && freeMaxs[d1] && freeMins[d2]) {
        freeRows[r] = 0;
        freeMaxs[d1] = 0;
        freeMins[d2] = 0;
        total += place(c + 1);
        freeRows[r] = 1;
        freeMaxs[d1] = 1;
        freeMins[d2] = 1;
      }
    }
    return total;
  }
  return place(0);
}

function sieve(n) {
  const isPrime = new Uint8Array(n + 1).fill(1);
  isPrime[0] = 0;
  isPrime[1] = 0;
  for (let p = 2; p * p <= n; p++) {
    if (isPrime[p]) {
      for (let j = p * p; j <= n; j += p) isPrime[j] = 0;
    }
  }
  let count = 0;
  for (let i = 2; i <= n; i++) {
    if (isPrime[i]) count++;
  }
  return count;
}

const BF_PROG =
  "+++++++++++++++[>++++++++++++[>++++++++++++++++++++[>+++>++>+++++<<<-]>.>.>.>[-]<<[>+>+++++++<<-]>.>.<<<<<-]<-]";

function brainfuck() {
  const n = BF_PROG.length;
  const code = new Uint8Array(n);
  const jumps = new Int32Array(n);
  const stack = [];
  for (let i = 0; i < n; i++) {
    const ch = BF_PROG.charCodeAt(i);
    code[i] = ch;
    if (ch === 91) stack.push(i);
    else if (ch === 93) {
      const j = stack.pop();
      jumps[i] = j;
      jumps[j] = i;
    }
  }
  const tape = new Uint8Array(256);
  let dp = 0;
  let ip = 0;
  let h = 0;
  while (ip < n) {
    const ch = code[ip];
    if (ch === 43) tape[dp] = (tape[dp] + 1) & 255;
    else if (ch === 45) tape[dp] = (tape[dp] - 1) & 255;
    else if (ch === 62) dp = (dp + 1) & 255;
    else if (ch === 60) dp = (dp - 1) & 255;
    else if (ch === 46) h = (h * 31 + tape[dp]) % MOD;
    else if (ch === 91) {
      if (tape[dp] === 0) ip = jumps[ip];
    } else if (ch === 93) {
      if (tape[dp] !== 0) ip = jumps[ip];
    }
    ip++;
  }
  return h;
}

function measure(name, expected, work) {
  const warm = work();
  if (warm !== expected) {
    throw new Error(`checksum mismatch for ${name}: ${warm} != ${expected}`);
  }
  const samples = [];
  for (let i = 0; i < 5; i++) {
    const t0 = performance.now();
    const res = work();
    const dt = performance.now() - t0;
    if (res !== expected) {
      throw new Error(`checksum mismatch for ${name}: ${res} != ${expected}`);
    }
    samples.push(dt);
  }
  samples.sort((a, b) => a - b);
  console.log(`BENCH:${name}:${samples[2].toFixed(4)}:${samples[0].toFixed(4)}:${samples[4].toFixed(4)}:${expected}`);
}

measure("fib_recursive", 2178309, () => fibRecursive(32));
measure("sum_loop", 999899587, () => sumLoop(200000));
measure("adt_eval", 66970, () => adtEval(14));
measure("struct_update", 506498624, () => structUpdate(50000));
measure("list_pipeline", 299980000, () => listPipeline(20000));
measure("map_aggregate", 200010000, () => mapAggregate(20000));
measure("map_large", 250024993, () => mapLarge(50000, 4096));
measure("binary_trees", 674478, () => binaryTrees(12));
measure("nbody", -169016442, () => nbody(10000));
measure("spectral_norm", 1274206093, () => spectralNorm(60));
measure("fannkuch", 1616022, () => fannkuch(8));
measure("queens", 724, () => queens(10));
measure("sieve", 5133, () => sieve(50000));
measure("brainfuck", 224623230, () => brainfuck());

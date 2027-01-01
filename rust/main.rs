use std::collections::HashMap;
use std::time::Instant;

const MOD: i64 = 1_000_000_007;

enum Tree {
    Leaf,
    Node(Box<Tree>, Box<Tree>),
}

#[derive(Clone, Copy)]
struct Body {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    mass: f64,
}

enum Expr {
    Lit(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Inc(Box<Expr>),
}

#[derive(Clone, Copy)]
struct Particle {
    x: i64,
    y: i64,
    z: i64,
    vx: i64,
    vy: i64,
    vz: i64,
}

fn fib_recursive(n: i64) -> i64 {
    if n < 2 {
        n
    } else {
        fib_recursive(n - 1) + fib_recursive(n - 2)
    }
}

fn sum_loop(n: i64) -> i64 {
    let mut acc: i64 = 0;
    for i in 0..n {
        acc = (acc + i * 3 + 1) % MOD;
    }
    acc
}

fn build_expr(depth: i64, seed: i64) -> Expr {
    if depth <= 0 {
        Expr::Lit((seed % 7) + 1)
    } else if depth % 3 == 0 {
        Expr::Add(
            Box::new(build_expr(depth - 1, seed * 2 + 1)),
            Box::new(build_expr(depth - 1, seed * 2 + 2)),
        )
    } else if depth % 3 == 1 {
        Expr::Inc(Box::new(Expr::Add(
            Box::new(build_expr(depth - 1, seed * 2 + 1)),
            Box::new(build_expr(depth - 1, seed * 2 + 3)),
        )))
    } else {
        Expr::Mul(
            Box::new(build_expr(depth - 1, seed * 2 + 1)),
            Box::new(Expr::Lit((seed % 3) + 1)),
        )
    }
}

fn eval_expr(expr: &Expr) -> i64 {
    match expr {
        Expr::Lit(v) => *v,
        Expr::Add(a, b) => (eval_expr(a) + eval_expr(b)) % MOD,
        Expr::Mul(a, b) => (eval_expr(a) * eval_expr(b)) % MOD,
        Expr::Inc(a) => (eval_expr(a) + 1) % MOD,
    }
}

fn adt_eval(depth: i64) -> i64 {
    let tree = build_expr(depth, 1);
    eval_expr(&tree)
}

fn step_particle(p: Particle, i: i64) -> Particle {
    Particle {
        x: (p.x + p.vx + i) % MOD,
        y: (p.y + p.vy + i * 2) % MOD,
        z: (p.z + p.vz + i * 3) % MOD,
        vx: (p.vx + 1) % 97,
        vy: (p.vy + 3) % 89,
        vz: (p.vz + 5) % 83,
    }
}

fn struct_update(n: i64) -> i64 {
    let mut p = Particle {
        x: 1,
        y: 2,
        z: 3,
        vx: 4,
        vy: 5,
        vz: 6,
    };
    for i in 0..n {
        p = step_particle(p, i);
    }
    (p.x + p.y + p.z) % MOD
}

fn list_pipeline(n: i64) -> i64 {
    let mut xs = Vec::with_capacity(n as usize);
    for i in 0..n {
        xs.push(i);
    }
    let evens: Vec<i64> = xs.into_iter().filter(|x| x % 2 == 0).collect();
    let mapped: Vec<i64> = evens.into_iter().map(|x| x * 3 + 1).collect();
    mapped.into_iter().fold(0i64, |acc, x| (acc + x) % MOD)
}

fn map_aggregate(n: i64) -> i64 {
    let mut table: HashMap<i64, i64> = HashMap::new();
    for i in 0..n {
        let k = (i * 17) % 256;
        let prev = *table.get(&k).unwrap_or(&0);
        table.insert(k, (prev + i + 1) % MOD);
    }
    let mut total: i64 = 0;
    for k in 0..256 {
        total = (total + *table.get(&k).unwrap_or(&0)) % MOD;
    }
    total
}

fn map_large(n: i64, buckets: i64) -> i64 {
    let mut table: HashMap<i64, i64> = HashMap::new();
    for i in 0..n {
        let k = (i * 4099) % buckets;
        let prev = *table.get(&k).unwrap_or(&0);
        table.insert(k, (prev + i + 1) % MOD);
    }
    let mut total: i64 = 0;
    for k in 0..buckets {
        total = (total + *table.get(&k).unwrap_or(&0)) % MOD;
    }
    total
}

fn build_tree(depth: i64) -> Tree {
    if depth <= 0 {
        Tree::Leaf
    } else {
        Tree::Node(Box::new(build_tree(depth - 1)), Box::new(build_tree(depth - 1)))
    }
}

fn check_tree(tree: &Tree) -> i64 {
    match tree {
        Tree::Leaf => 1,
        Tree::Node(l, r) => 1 + check_tree(l) + check_tree(r),
    }
}

fn binary_trees(max_depth: i64) -> i64 {
    let min_depth = 4;
    let stretch_depth = max_depth + 1;
    let stretch_check = check_tree(&build_tree(stretch_depth));
    let long_lived = build_tree(max_depth);
    let mut total: i64 = 0;
    let mut d = min_depth;
    while d <= max_depth {
        let iterations = 1i64 << (max_depth - d + min_depth);
        let mut check: i64 = 0;
        for _ in 0..iterations {
            check += check_tree(&build_tree(d));
        }
        total += check;
        d += 2;
    }
    stretch_check + total + check_tree(&long_lived)
}

fn nbody(steps: i64) -> i64 {
    const PI: f64 = 3.141592653589793;
    const SOLAR_MASS: f64 = 4.0 * PI * PI;
    const DAYS_PER_YEAR: f64 = 365.24;

    let mut bodies = [
        Body {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            mass: SOLAR_MASS,
        },
        Body {
            x: 4.84143144246472090e+00,
            y: -1.16032004402742839e+00,
            z: -1.03622044471123109e-01,
            vx: 1.66007664274403694e-03 * DAYS_PER_YEAR,
            vy: 7.69901118419740425e-03 * DAYS_PER_YEAR,
            vz: -6.90460016972063023e-05 * DAYS_PER_YEAR,
            mass: 9.54791938424326609e-04 * SOLAR_MASS,
        },
        Body {
            x: 8.34336671824457987e+00,
            y: 4.12479856412430479e+00,
            z: -4.03523417114321381e-01,
            vx: -2.76742510726862411e-03 * DAYS_PER_YEAR,
            vy: 4.99852801234917238e-03 * DAYS_PER_YEAR,
            vz: 2.30417297573763929e-05 * DAYS_PER_YEAR,
            mass: 2.85885980666130812e-04 * SOLAR_MASS,
        },
        Body {
            x: 1.28943695621391310e+01,
            y: -1.51111514016986312e+01,
            z: -2.23307578892655734e-01,
            vx: 2.96460137564761618e-03 * DAYS_PER_YEAR,
            vy: 2.37847173959480950e-03 * DAYS_PER_YEAR,
            vz: -2.96589568540237556e-05 * DAYS_PER_YEAR,
            mass: 4.36624404335156298e-05 * SOLAR_MASS,
        },
        Body {
            x: 1.53796971148509165e+01,
            y: -2.59193146099879641e+01,
            z: 1.79258772950371181e-01,
            vx: 2.68067772490389322e-03 * DAYS_PER_YEAR,
            vy: 1.62824170038242295e-03 * DAYS_PER_YEAR,
            vz: -9.51592254519715870e-05 * DAYS_PER_YEAR,
            mass: 5.15138902046611451e-05 * SOLAR_MASS,
        },
    ];

    let (mut px, mut py, mut pz) = (0.0, 0.0, 0.0);
    for b in &bodies {
        px += b.vx * b.mass;
        py += b.vy * b.mass;
        pz += b.vz * b.mass;
    }
    bodies[0].vx = -px / SOLAR_MASS;
    bodies[0].vy = -py / SOLAR_MASS;
    bodies[0].vz = -pz / SOLAR_MASS;

    let dt = 0.01;
    for _ in 0..steps {
        for i in 0..5 {
            for j in (i + 1)..5 {
                let dx = bodies[i].x - bodies[j].x;
                let dy = bodies[i].y - bodies[j].y;
                let dz = bodies[i].z - bodies[j].z;
                let dsq = dx * dx + dy * dy + dz * dz;
                let mag = dt / (dsq * dsq.sqrt());
                let mi = bodies[i].mass;
                let mj = bodies[j].mass;
                bodies[i].vx -= dx * mj * mag;
                bodies[i].vy -= dy * mj * mag;
                bodies[i].vz -= dz * mj * mag;
                bodies[j].vx += dx * mi * mag;
                bodies[j].vy += dy * mi * mag;
                bodies[j].vz += dz * mi * mag;
            }
        }
        for b in &mut bodies {
            b.x += dt * b.vx;
            b.y += dt * b.vy;
            b.z += dt * b.vz;
        }
    }

    let mut e = 0.0;
    for i in 0..5 {
        let bi = bodies[i];
        e += 0.5 * bi.mass * (bi.vx * bi.vx + bi.vy * bi.vy + bi.vz * bi.vz);
        for j in (i + 1)..5 {
            let bj = bodies[j];
            let dx = bi.x - bj.x;
            let dy = bi.y - bj.y;
            let dz = bi.z - bj.z;
            e -= (bi.mass * bj.mass) / (dx * dx + dy * dy + dz * dz).sqrt();
        }
    }
    (e * 1e9).floor() as i64
}

fn eval_a(i: usize, j: usize) -> f64 {
    let ij = i + j;
    1.0 / ((ij * (ij + 1)) / 2 + i + 1) as f64
}

fn eval_a_times_u(n: usize, u: &[f64]) -> Vec<f64> {
    let mut v = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..n {
            sum += eval_a(i, j) * u[j];
        }
        v[i] = sum;
    }
    v
}

fn eval_at_times_u(n: usize, u: &[f64]) -> Vec<f64> {
    let mut v = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..n {
            sum += eval_a(j, i) * u[j];
        }
        v[i] = sum;
    }
    v
}

fn spectral_norm(n: usize) -> i64 {
    let mut u = vec![1.0; n];
    let mut v = vec![0.0; n];
    for _ in 0..10 {
        v = eval_at_times_u(n, &eval_a_times_u(n, &u));
        u = eval_at_times_u(n, &eval_a_times_u(n, &v));
    }
    let mut vbv = 0.0;
    let mut vv = 0.0;
    for i in 0..n {
        vbv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    ((vbv / vv).sqrt() * 1e9).floor() as i64
}

fn fannkuch(n: usize) -> i64 {
    let mut perm = vec![0usize; n];
    let mut perm1: Vec<usize> = (0..n).collect();
    let mut count = vec![0usize; n];
    let mut max_flips: i64 = 0;
    let mut checksum: i64 = 0;
    let mut perm_count: i64 = 0;
    let mut r = n;
    loop {
        while r != 1 {
            count[r - 1] = r;
            r -= 1;
        }
        perm.copy_from_slice(&perm1);
        let mut flips: i64 = 0;
        loop {
            let k = perm[0];
            if k == 0 {
                break;
            }
            let k2 = (k + 1) / 2;
            for i in 0..k2 {
                perm.swap(i, k - i);
            }
            flips += 1;
        }
        if flips > max_flips {
            max_flips = flips;
        }
        if perm_count % 2 == 0 {
            checksum += flips;
        } else {
            checksum -= flips;
        }
        loop {
            if r == n {
                return checksum * 1000 + max_flips;
            }
            let perm0 = perm1[0];
            for i in 0..r {
                perm1[i] = perm1[i + 1];
            }
            perm1[r] = perm0;
            count[r] -= 1;
            if count[r] > 0 {
                break;
            }
            r += 1;
        }
        perm_count += 1;
    }
}

fn place_queen(
    n: usize,
    c: usize,
    free_rows: &mut [bool],
    free_maxs: &mut [bool],
    free_mins: &mut [bool],
) -> i64 {
    if c == n {
        return 1;
    }
    let mut total: i64 = 0;
    for r in 0..n {
        let d1 = c + r;
        let d2 = c + n - 1 - r;
        if free_rows[r] && free_maxs[d1] && free_mins[d2] {
            free_rows[r] = false;
            free_maxs[d1] = false;
            free_mins[d2] = false;
            total += place_queen(n, c + 1, free_rows, free_maxs, free_mins);
            free_rows[r] = true;
            free_maxs[d1] = true;
            free_mins[d2] = true;
        }
    }
    total
}

fn queens(n: usize) -> i64 {
    let mut free_rows = vec![true; n];
    let mut free_maxs = vec![true; 2 * n];
    let mut free_mins = vec![true; 2 * n];
    place_queen(n, 0, &mut free_rows, &mut free_maxs, &mut free_mins)
}

fn sieve(n: usize) -> i64 {
    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2;
    while p * p <= n {
        if is_prime[p] {
            let mut j = p * p;
            while j <= n {
                is_prime[j] = false;
                j += p;
            }
        }
        p += 1;
    }
    let mut count: i64 = 0;
    for i in 2..=n {
        if is_prime[i] {
            count += 1;
        }
    }
    count
}

const BF_PROG: &[u8] = b"+++++++++++++++[>++++++++++++[>++++++++++++++++++++[>+++>++>+++++<<<-]>.>.>.>[-]<<[>+>+++++++<<-]>.>.<<<<<-]<-]";

fn brainfuck() -> i64 {
    let n = BF_PROG.len();
    let mut jumps = vec![0usize; n];
    let mut stack = Vec::new();
    for i in 0..n {
        match BF_PROG[i] {
            b'[' => stack.push(i),
            b']' => {
                let j = stack.pop().unwrap();
                jumps[i] = j;
                jumps[j] = i;
            }
            _ => {}
        }
    }
    let mut tape = [0u8; 256];
    let mut dp: usize = 0;
    let mut ip: usize = 0;
    let mut h: i64 = 0;
    while ip < n {
        match BF_PROG[ip] {
            b'+' => tape[dp] = tape[dp].wrapping_add(1),
            b'-' => tape[dp] = tape[dp].wrapping_sub(1),
            b'>' => dp = (dp + 1) & 255,
            b'<' => dp = dp.wrapping_sub(1) & 255,
            b'.' => h = (h * 31 + tape[dp] as i64) % MOD,
            b'[' => {
                if tape[dp] == 0 {
                    ip = jumps[ip];
                }
            }
            b']' => {
                if tape[dp] != 0 {
                    ip = jumps[ip];
                }
            }
            _ => {}
        }
        ip += 1;
    }
    h
}

fn measure<F: Fn() -> i64>(name: &str, expected: i64, work: F) {
    let warm = std::hint::black_box(work());
    assert_eq!(warm, expected, "checksum mismatch for {name}");
    let mut samples = Vec::with_capacity(5);
    for _ in 0..5 {
        let t0 = Instant::now();
        let res = std::hint::black_box(work());
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(res, expected, "checksum mismatch for {name}");
        samples.push(dt);
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    println!(
        "BENCH:{}:{:.4}:{:.4}:{:.4}:{}",
        name, samples[2], samples[0], samples[4], expected
    );
}

fn main() {
    measure("fib_recursive", 2_178_309, || fib_recursive(std::hint::black_box(32)));
    measure("sum_loop", 999_899_587, || sum_loop(std::hint::black_box(200_000)));
    measure("adt_eval", 66_970, || adt_eval(std::hint::black_box(14)));
    measure("struct_update", 506_498_624, || struct_update(std::hint::black_box(50_000)));
    measure("list_pipeline", 299_980_000, || list_pipeline(std::hint::black_box(20_000)));
    measure("map_aggregate", 200_010_000, || map_aggregate(std::hint::black_box(20_000)));
    measure("map_large", 250_024_993, || {
        map_large(std::hint::black_box(50_000), std::hint::black_box(4_096))
    });
    measure("binary_trees", 674_478, || binary_trees(std::hint::black_box(12)));
    measure("nbody", -169_016_442, || nbody(std::hint::black_box(10_000)));
    measure("spectral_norm", 1_274_206_093, || spectral_norm(std::hint::black_box(60)));
    measure("fannkuch", 1_616_022, || fannkuch(std::hint::black_box(8)));
    measure("queens", 724, || queens(std::hint::black_box(10)));
    measure("sieve", 5_133, || sieve(std::hint::black_box(50_000)));
    measure("brainfuck", 224_623_230, || brainfuck());
}

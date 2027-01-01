const MOD : Int64 = 1000000007L

enum Tree {
  Leaf
  Node(Tree, Tree)
}

struct Body {
  mut x : Double
  mut y : Double
  mut z : Double
  mut vx : Double
  mut vy : Double
  mut vz : Double
  mass : Double
}

enum Expr {
  Lit(Int64)
  Add(Expr, Expr)
  Mul(Expr, Expr)
  Inc(Expr)
}

struct Particle {
  x : Int64
  y : Int64
  z : Int64
  vx : Int64
  vy : Int64
  vz : Int64
}

pub fn fib_recursive(n : Int64) -> Int64 {
  if n < 2L {
    n
  } else {
    fib_recursive(n - 1L) + fib_recursive(n - 2L)
  }
}

pub fn sum_loop(n : Int64) -> Int64 {
  let mut acc = 0L
  let mut i = 0L
  while i < n {
    acc = (acc + i * 3L + 1L) % MOD
    i = i + 1L
  }
  acc
}

fn build_expr(depth : Int64, seed : Int64) -> Expr {
  if depth <= 0L {
    Lit(seed % 7L + 1L)
  } else if depth % 3L == 0L {
    Add(build_expr(depth - 1L, seed * 2L + 1L), build_expr(depth - 1L, seed * 2L + 2L))
  } else if depth % 3L == 1L {
    Inc(Add(build_expr(depth - 1L, seed * 2L + 1L), build_expr(depth - 1L, seed * 2L + 3L)))
  } else {
    Mul(build_expr(depth - 1L, seed * 2L + 1L), Lit(seed % 3L + 1L))
  }
}

fn eval_expr(e : Expr) -> Int64 {
  match e {
    Lit(v) => v
    Add(a, b) => (eval_expr(a) + eval_expr(b)) % MOD
    Mul(a, b) => (eval_expr(a) * eval_expr(b)) % MOD
    Inc(a) => (eval_expr(a) + 1L) % MOD
  }
}

pub fn adt_eval(depth : Int64) -> Int64 {
  eval_expr(build_expr(depth, 1L))
}

fn step_particle(p : Particle, i : Int64) -> Particle {
  {
    x: (p.x + p.vx + i) % MOD,
    y: (p.y + p.vy + i * 2L) % MOD,
    z: (p.z + p.vz + i * 3L) % MOD,
    vx: (p.vx + 1L) % 97L,
    vy: (p.vy + 3L) % 89L,
    vz: (p.vz + 5L) % 83L,
  }
}

pub fn struct_update(n : Int64) -> Int64 {
  let mut p : Particle = { x: 1L, y: 2L, z: 3L, vx: 4L, vy: 5L, vz: 6L }
  let mut i = 0L
  while i < n {
    p = step_particle(p, i)
    i = i + 1L
  }
  (p.x + p.y + p.z) % MOD
}

pub fn list_pipeline(n : Int64) -> Int64 {
  let xs : Array[Int64] = []
  let mut i = 0L
  while i < n {
    xs.push(i)
    i = i + 1L
  }
  let evens = xs.filter(fn(x) { x % 2L == 0L })
  let mapped = evens.map(fn(x) { x * 3L + 1L })
  let mut acc = 0L
  for x in mapped {
    acc = (acc + x) % MOD
  }
  acc
}

pub fn map_aggregate(n : Int64) -> Int64 {
  let table : Map[Int64, Int64] = Map::new()
  let mut i = 0L
  while i < n {
    let k = i * 17L % 256L
    let prev = table.get(k).unwrap_or(0L)
    table[k] = (prev + i + 1L) % MOD
    i = i + 1L
  }
  let mut total = 0L
  let mut k = 0L
  while k < 256L {
    total = (total + table.get(k).unwrap_or(0L)) % MOD
    k = k + 1L
  }
  total
}

pub fn map_large(n : Int64, buckets : Int64) -> Int64 {
  let table : Map[Int64, Int64] = Map::new()
  let mut i = 0L
  while i < n {
    let k = i * 4099L % buckets
    let prev = table.get(k).unwrap_or(0L)
    table[k] = (prev + i + 1L) % MOD
    i = i + 1L
  }
  let mut total = 0L
  let mut k = 0L
  while k < buckets {
    total = (total + table.get(k).unwrap_or(0L)) % MOD
    k = k + 1L
  }
  total
}

pub fn run_fib() -> Double {
  fib_recursive(32L).to_double()
}

pub fn run_sum() -> Double {
  sum_loop(200000L).to_double()
}

pub fn run_adt() -> Double {
  adt_eval(14L).to_double()
}

pub fn run_struct() -> Double {
  struct_update(50000L).to_double()
}

pub fn run_list() -> Double {
  list_pipeline(20000L).to_double()
}

pub fn run_map() -> Double {
  map_aggregate(20000L).to_double()
}

pub fn run_map_large() -> Double {
  map_large(50000L, 4096L).to_double()
}

fn build_tree(depth : Int) -> Tree {
  if depth <= 0 {
    Leaf
  } else {
    Node(build_tree(depth - 1), build_tree(depth - 1))
  }
}

fn check_tree(t : Tree) -> Int64 {
  match t {
    Leaf => 1L
    Node(l, r) => 1L + check_tree(l) + check_tree(r)
  }
}

pub fn binary_trees(max_depth : Int) -> Int64 {
  let min_depth = 4
  let stretch_depth = max_depth + 1
  let stretch_check = check_tree(build_tree(stretch_depth))
  let long_lived = build_tree(max_depth)
  let mut total = 0L
  let mut d = min_depth
  while d <= max_depth {
    let iterations = 1 << (max_depth - d + min_depth)
    let mut check = 0L
    let mut i = 0
    while i < iterations {
      check = check + check_tree(build_tree(d))
      i = i + 1
    }
    total = total + check
    d = d + 2
  }
  stretch_check + total + check_tree(long_lived)
}

pub fn nbody(steps : Int) -> Int64 {
  let pi = 3.141592653589793
  let solar_mass = 4.0 * pi * pi
  let days_per_year = 365.24
  let bodies : Array[Body] = [
    { x: 0.0, y: 0.0, z: 0.0, vx: 0.0, vy: 0.0, vz: 0.0, mass: solar_mass },
    {
      x: 4.84143144246472090e+00,
      y: -1.16032004402742839e+00,
      z: -1.03622044471123109e-01,
      vx: 1.66007664274403694e-03 * days_per_year,
      vy: 7.69901118419740425e-03 * days_per_year,
      vz: -6.90460016972063023e-05 * days_per_year,
      mass: 9.54791938424326609e-04 * solar_mass,
    },
    {
      x: 8.34336671824457987e+00,
      y: 4.12479856412430479e+00,
      z: -4.03523417114321381e-01,
      vx: -2.76742510726862411e-03 * days_per_year,
      vy: 4.99852801234917238e-03 * days_per_year,
      vz: 2.30417297573763929e-05 * days_per_year,
      mass: 2.85885980666130812e-04 * solar_mass,
    },
    {
      x: 1.28943695621391310e+01,
      y: -1.51111514016986312e+01,
      z: -2.23307578892655734e-01,
      vx: 2.96460137564761618e-03 * days_per_year,
      vy: 2.37847173959480950e-03 * days_per_year,
      vz: -2.96589568540237556e-05 * days_per_year,
      mass: 4.36624404335156298e-05 * solar_mass,
    },
    {
      x: 1.53796971148509165e+01,
      y: -2.59193146099879641e+01,
      z: 1.79258772950371181e-01,
      vx: 2.68067772490389322e-03 * days_per_year,
      vy: 1.62824170038242295e-03 * days_per_year,
      vz: -9.51592254519715870e-05 * days_per_year,
      mass: 5.15138902046611451e-05 * solar_mass,
    },
  ]
  let mut px = 0.0
  let mut py = 0.0
  let mut pz = 0.0
  for i = 0; i < 5; i = i + 1 {
    px = px + bodies[i].vx * bodies[i].mass
    py = py + bodies[i].vy * bodies[i].mass
    pz = pz + bodies[i].vz * bodies[i].mass
  }
  bodies[0].vx = -px / solar_mass
  bodies[0].vy = -py / solar_mass
  bodies[0].vz = -pz / solar_mass
  let dt = 0.01
  let mut step = 0
  while step < steps {
    let mut i = 0
    while i < 5 {
      let bi = bodies[i]
      let mut j = i + 1
      while j < 5 {
        let bj = bodies[j]
        let dx = bi.x - bj.x
        let dy = bi.y - bj.y
        let dz = bi.z - bj.z
        let dsq = dx * dx + dy * dy + dz * dz
        let mag = dt / (dsq * dsq.sqrt())
        bi.vx = bi.vx - dx * bj.mass * mag
        bi.vy = bi.vy - dy * bj.mass * mag
        bi.vz = bi.vz - dz * bj.mass * mag
        bj.vx = bj.vx + dx * bi.mass * mag
        bj.vy = bj.vy + dy * bi.mass * mag
        bj.vz = bj.vz + dz * bi.mass * mag
        j = j + 1
      }
      i = i + 1
    }
    let mut k = 0
    while k < 5 {
      let b = bodies[k]
      b.x = b.x + dt * b.vx
      b.y = b.y + dt * b.vy
      b.z = b.z + dt * b.vz
      k = k + 1
    }
    step = step + 1
  }
  let mut e = 0.0
  let mut i = 0
  while i < 5 {
    let bi = bodies[i]
    e = e + 0.5 * bi.mass * (bi.vx * bi.vx + bi.vy * bi.vy + bi.vz * bi.vz)
    let mut j = i + 1
    while j < 5 {
      let bj = bodies[j]
      let dx = bi.x - bj.x
      let dy = bi.y - bj.y
      let dz = bi.z - bj.z
      e = e - bi.mass * bj.mass / (dx * dx + dy * dy + dz * dz).sqrt()
      j = j + 1
    }
    i = i + 1
  }
  (e * 1.0e9).floor().to_int64()
}

fn eval_a(i : Int, j : Int) -> Double {
  let ij = i + j
  1.0 / ((ij * (ij + 1)) / 2 + i + 1).to_double()
}

fn eval_a_times_u(n : Int, u : Array[Double]) -> Array[Double] {
  let v = Array::make(n, 0.0)
  let mut i = 0
  while i < n {
    let mut sum = 0.0
    let mut j = 0
    while j < n {
      sum = sum + eval_a(i, j) * u[j]
      j = j + 1
    }
    v[i] = sum
    i = i + 1
  }
  v
}

fn eval_at_times_u(n : Int, u : Array[Double]) -> Array[Double] {
  let v = Array::make(n, 0.0)
  let mut i = 0
  while i < n {
    let mut sum = 0.0
    let mut j = 0
    while j < n {
      sum = sum + eval_a(j, i) * u[j]
      j = j + 1
    }
    v[i] = sum
    i = i + 1
  }
  v
}

pub fn spectral_norm(n : Int) -> Int64 {
  let mut u = Array::make(n, 1.0)
  let mut v = Array::make(n, 0.0)
  let mut iter = 0
  while iter < 10 {
    v = eval_at_times_u(n, eval_a_times_u(n, u))
    u = eval_at_times_u(n, eval_a_times_u(n, v))
    iter = iter + 1
  }
  let mut vbv = 0.0
  let mut vv = 0.0
  let mut i = 0
  while i < n {
    vbv = vbv + u[i] * v[i]
    vv = vv + v[i] * v[i]
    i = i + 1
  }
  ((vbv / vv).sqrt() * 1.0e9).floor().to_int64()
}

pub fn fannkuch(n : Int) -> Int64 {
  let perm = Array::make(n, 0)
  let perm1 = Array::make(n, 0)
  let count = Array::make(n, 0)
  for i = 0; i < n; i = i + 1 {
    perm1[i] = i
  }
  let mut max_flips = 0L
  let mut checksum = 0L
  let mut perm_count = 0L
  let mut r = n
  while true {
    while r != 1 {
      count[r - 1] = r
      r = r - 1
    }
    for i = 0; i < n; i = i + 1 {
      perm[i] = perm1[i]
    }
    let mut flips = 0L
    while true {
      let k = perm[0]
      if k == 0 {
        break
      }
      let k2 = (k + 1) / 2
      let mut i = 0
      while i < k2 {
        let tmp = perm[i]
        perm[i] = perm[k - i]
        perm[k - i] = tmp
        i = i + 1
      }
      flips = flips + 1L
    }
    if flips > max_flips {
      max_flips = flips
    }
    if perm_count % 2L == 0L {
      checksum = checksum + flips
    } else {
      checksum = checksum - flips
    }
    while true {
      if r == n {
        return checksum * 1000L + max_flips
      }
      let perm0 = perm1[0]
      let mut i = 0
      while i < r {
        perm1[i] = perm1[i + 1]
        i = i + 1
      }
      perm1[r] = perm0
      count[r] = count[r] - 1
      if count[r] > 0 {
        break
      }
      r = r + 1
    }
    perm_count = perm_count + 1L
  }
  0L
}

fn place_queen(
  n : Int,
  c : Int,
  free_rows : Array[Bool],
  free_maxs : Array[Bool],
  free_mins : Array[Bool]
) -> Int64 {
  if c == n {
    return 1L
  }
  let mut total = 0L
  let mut r = 0
  while r < n {
    let d1 = c + r
    let d2 = c + n - 1 - r
    if free_rows[r] && free_maxs[d1] && free_mins[d2] {
      free_rows[r] = false
      free_maxs[d1] = false
      free_mins[d2] = false
      total = total + place_queen(n, c + 1, free_rows, free_maxs, free_mins)
      free_rows[r] = true
      free_maxs[d1] = true
      free_mins[d2] = true
    }
    r = r + 1
  }
  total
}

pub fn queens(n : Int) -> Int64 {
  let free_rows = Array::make(n, true)
  let free_maxs = Array::make(2 * n, true)
  let free_mins = Array::make(2 * n, true)
  place_queen(n, 0, free_rows, free_maxs, free_mins)
}

pub fn sieve(n : Int) -> Int64 {
  let is_prime = Array::make(n + 1, true)
  is_prime[0] = false
  is_prime[1] = false
  let mut p = 2
  while p * p <= n {
    if is_prime[p] {
      let mut j = p * p
      while j <= n {
        is_prime[j] = false
        j = j + p
      }
    }
    p = p + 1
  }
  let mut count = 0L
  let mut i = 2
  while i <= n {
    if is_prime[i] {
      count = count + 1L
    }
    i = i + 1
  }
  count
}

const BF_PROG : String = "+++++++++++++++[>++++++++++++[>++++++++++++++++++++[>+++>++>+++++<<<-]>.>.>.>[-]<<[>+>+++++++<<-]>.>.<<<<<-]<-]"

pub fn brainfuck() -> Int64 {
  let n = BF_PROG.length()
  let code = Array::make(n, 0)
  let jumps = Array::make(n, 0)
  let stack : Array[Int] = []
  let mut i = 0
  while i < n {
    let ch = BF_PROG.code_unit_at(i).to_int()
    code[i] = ch
    if ch == 91 {
      stack.push(i)
    } else if ch == 93 {
      let j = stack.pop().unwrap()
      jumps[i] = j
      jumps[j] = i
    }
    i = i + 1
  }
  let tape = Array::make(256, 0)
  let mut dp = 0
  let mut ip = 0
  let mut h = 0L
  while ip < n {
    let ch = code[ip]
    if ch == 43 {
      tape[dp] = (tape[dp] + 1) & 255
    } else if ch == 45 {
      tape[dp] = (tape[dp] - 1) & 255
    } else if ch == 62 {
      dp = (dp + 1) & 255
    } else if ch == 60 {
      dp = (dp - 1) & 255
    } else if ch == 46 {
      h = (h * 31L + tape[dp].to_int64()) % MOD
    } else if ch == 91 {
      if tape[dp] == 0 {
        ip = jumps[ip]
      }
    } else if ch == 93 {
      if tape[dp] != 0 {
        ip = jumps[ip]
      }
    }
    ip = ip + 1
  }
  h
}

pub fn run_binary_trees() -> Double {
  binary_trees(12).to_double()
}

pub fn run_nbody() -> Double {
  nbody(10000).to_double()
}

pub fn run_spectral_norm() -> Double {
  spectral_norm(60).to_double()
}

pub fn run_fannkuch() -> Double {
  fannkuch(8).to_double()
}

pub fn run_queens() -> Double {
  queens(10).to_double()
}

pub fn run_sieve() -> Double {
  sieve(50000).to_double()
}

pub fn run_brainfuck() -> Double {
  brainfuck().to_double()
}

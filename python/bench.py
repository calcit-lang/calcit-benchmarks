import math
import time
from dataclasses import dataclass

MOD = 1_000_000_007


@dataclass(slots=True)
class Lit:
    v: int


@dataclass(slots=True)
class Add:
    a: object
    b: object


@dataclass(slots=True)
class Mul:
    a: object
    b: object


@dataclass(slots=True)
class Inc:
    a: object


@dataclass(slots=True)
class Particle:
    x: int
    y: int
    z: int
    vx: int
    vy: int
    vz: int


def fib_recursive(n: int) -> int:
    if n < 2:
        return n
    return fib_recursive(n - 1) + fib_recursive(n - 2)


def sum_loop(n: int) -> int:
    acc = 0
    for i in range(n):
        acc = (acc + i * 3 + 1) % MOD
    return acc


def build_expr(depth: int, seed: int):
    if depth <= 0:
        return Lit((seed % 7) + 1)
    r = depth % 3
    if r == 0:
        return Add(build_expr(depth - 1, seed * 2 + 1), build_expr(depth - 1, seed * 2 + 2))
    if r == 1:
        return Inc(Add(build_expr(depth - 1, seed * 2 + 1), build_expr(depth - 1, seed * 2 + 3)))
    return Mul(build_expr(depth - 1, seed * 2 + 1), Lit((seed % 3) + 1))


def eval_expr(expr) -> int:
    match expr:
        case Lit(v):
            return v
        case Add(a, b):
            return (eval_expr(a) + eval_expr(b)) % MOD
        case Mul(a, b):
            return (eval_expr(a) * eval_expr(b)) % MOD
        case Inc(a):
            return (eval_expr(a) + 1) % MOD
        case _:
            raise ValueError("unreachable")


def adt_eval(depth: int) -> int:
    return eval_expr(build_expr(depth, 1))


def step_particle(p: Particle, i: int) -> Particle:
    return Particle(
        x=(p.x + p.vx + i) % MOD,
        y=(p.y + p.vy + i * 2) % MOD,
        z=(p.z + p.vz + i * 3) % MOD,
        vx=(p.vx + 1) % 97,
        vy=(p.vy + 3) % 89,
        vz=(p.vz + 5) % 83,
    )


def struct_update(n: int) -> int:
    p = Particle(1, 2, 3, 4, 5, 6)
    for i in range(n):
        p = step_particle(p, i)
    return (p.x + p.y + p.z) % MOD


def list_pipeline(n: int) -> int:
    xs = list(range(n))
    evens = [x for x in xs if x % 2 == 0]
    mapped = [x * 3 + 1 for x in evens]
    acc = 0
    for x in mapped:
        acc = (acc + x) % MOD
    return acc


def map_aggregate(n: int) -> int:
    table: dict[int, int] = {}
    for i in range(n):
        k = (i * 17) % 256
        table[k] = (table.get(k, 0) + i + 1) % MOD
    total = 0
    for k in range(256):
        total = (total + table.get(k, 0)) % MOD
    return total


def map_large(n: int, buckets: int) -> int:
    table: dict[int, int] = {}
    for i in range(n):
        k = (i * 4099) % buckets
        table[k] = (table.get(k, 0) + i + 1) % MOD
    total = 0
    for k in range(buckets):
        total = (total + table.get(k, 0)) % MOD
    return total


class TreeNode:
    __slots__ = ("left", "right")

    def __init__(self, left, right):
        self.left = left
        self.right = right


def build_tree(depth: int):
    if depth <= 0:
        return None
    return TreeNode(build_tree(depth - 1), build_tree(depth - 1))


def check_tree(node) -> int:
    if node is None:
        return 1
    return 1 + check_tree(node.left) + check_tree(node.right)


def binary_trees(max_depth: int) -> int:
    min_depth = 4
    stretch_check = check_tree(build_tree(max_depth + 1))
    long_lived = build_tree(max_depth)
    total = 0
    for d in range(min_depth, max_depth + 1, 2):
        iterations = 1 << (max_depth - d + min_depth)
        check = 0
        for _ in range(iterations):
            check += check_tree(build_tree(d))
        total += check
    return stretch_check + total + check_tree(long_lived)


def nbody(steps: int) -> int:
    pi = 3.141592653589793
    solar_mass = 4.0 * pi * pi
    days_per_year = 365.24
    bodies = [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, solar_mass],
        [
            4.84143144246472090e+00,
            -1.16032004402742839e+00,
            -1.03622044471123109e-01,
            1.66007664274403694e-03 * days_per_year,
            7.69901118419740425e-03 * days_per_year,
            -6.90460016972063023e-05 * days_per_year,
            9.54791938424326609e-04 * solar_mass,
        ],
        [
            8.34336671824457987e+00,
            4.12479856412430479e+00,
            -4.03523417114321381e-01,
            -2.76742510726862411e-03 * days_per_year,
            4.99852801234917238e-03 * days_per_year,
            2.30417297573763929e-05 * days_per_year,
            2.85885980666130812e-04 * solar_mass,
        ],
        [
            1.28943695621391310e+01,
            -1.51111514016986312e+01,
            -2.23307578892655734e-01,
            2.96460137564761618e-03 * days_per_year,
            2.37847173959480950e-03 * days_per_year,
            -2.96589568540237556e-05 * days_per_year,
            4.36624404335156298e-05 * solar_mass,
        ],
        [
            1.53796971148509165e+01,
            -2.59193146099879641e+01,
            1.79258772950371181e-01,
            2.68067772490389322e-03 * days_per_year,
            1.62824170038242295e-03 * days_per_year,
            -9.51592254519715870e-05 * days_per_year,
            5.15138902046611451e-05 * solar_mass,
        ],
    ]
    px = py = pz = 0.0
    for b in bodies:
        px += b[3] * b[6]
        py += b[4] * b[6]
        pz += b[5] * b[6]
    bodies[0][3] = -px / solar_mass
    bodies[0][4] = -py / solar_mass
    bodies[0][5] = -pz / solar_mass

    dt = 0.01
    for _ in range(steps):
        for i in range(5):
            bi = bodies[i]
            for j in range(i + 1, 5):
                bj = bodies[j]
                dx = bi[0] - bj[0]
                dy = bi[1] - bj[1]
                dz = bi[2] - bj[2]
                dsq = dx * dx + dy * dy + dz * dz
                mag = dt / (dsq * math.sqrt(dsq))
                bi[3] -= dx * bj[6] * mag
                bi[4] -= dy * bj[6] * mag
                bi[5] -= dz * bj[6] * mag
                bj[3] += dx * bi[6] * mag
                bj[4] += dy * bi[6] * mag
                bj[5] += dz * bi[6] * mag
        for b in bodies:
            b[0] += dt * b[3]
            b[1] += dt * b[4]
            b[2] += dt * b[5]

    e = 0.0
    for i in range(5):
        bi = bodies[i]
        e += 0.5 * bi[6] * (bi[3] * bi[3] + bi[4] * bi[4] + bi[5] * bi[5])
        for j in range(i + 1, 5):
            bj = bodies[j]
            dx = bi[0] - bj[0]
            dy = bi[1] - bj[1]
            dz = bi[2] - bj[2]
            e -= (bi[6] * bj[6]) / math.sqrt(dx * dx + dy * dy + dz * dz)
    return math.floor(e * 1e9)


def eval_a(i: int, j: int) -> float:
    ij = i + j
    return 1.0 / ((ij * (ij + 1)) // 2 + i + 1)


def eval_a_times_u(n: int, u: list[float]) -> list[float]:
    return [sum(eval_a(i, j) * u[j] for j in range(n)) for i in range(n)]


def eval_at_times_u(n: int, u: list[float]) -> list[float]:
    return [sum(eval_a(j, i) * u[j] for j in range(n)) for i in range(n)]


def spectral_norm(n: int) -> int:
    u = [1.0] * n
    v = [0.0] * n
    for _ in range(10):
        v = eval_at_times_u(n, eval_a_times_u(n, u))
        u = eval_at_times_u(n, eval_a_times_u(n, v))
    vbv = sum(u[i] * v[i] for i in range(n))
    vv = sum(v[i] * v[i] for i in range(n))
    return math.floor(math.sqrt(vbv / vv) * 1e9)


def fannkuch(n: int) -> int:
    perm = [0] * n
    perm1 = list(range(n))
    count = [0] * n
    max_flips = 0
    checksum = 0
    perm_count = 0
    r = n
    while True:
        while r != 1:
            count[r - 1] = r
            r -= 1
        for i in range(n):
            perm[i] = perm1[i]
        flips = 0
        while True:
            k = perm[0]
            if k == 0:
                break
            k2 = (k + 1) // 2
            for i in range(k2):
                perm[i], perm[k - i] = perm[k - i], perm[i]
            flips += 1
        if flips > max_flips:
            max_flips = flips
        if perm_count % 2 == 0:
            checksum += flips
        else:
            checksum -= flips
        while True:
            if r == n:
                return checksum * 1000 + max_flips
            perm0 = perm1[0]
            for i in range(r):
                perm1[i] = perm1[i + 1]
            perm1[r] = perm0
            count[r] -= 1
            if count[r] > 0:
                break
            r += 1
        perm_count += 1


def queens(n: int) -> int:
    free_rows = [True] * n
    free_maxs = [True] * (2 * n)
    free_mins = [True] * (2 * n)

    def place(c: int) -> int:
        if c == n:
            return 1
        total = 0
        for r in range(n):
            d1 = c + r
            d2 = c + n - 1 - r
            if free_rows[r] and free_maxs[d1] and free_mins[d2]:
                free_rows[r] = False
                free_maxs[d1] = False
                free_mins[d2] = False
                total += place(c + 1)
                free_rows[r] = True
                free_maxs[d1] = True
                free_mins[d2] = True
        return total

    return place(0)


def sieve(n: int) -> int:
    is_prime = [True] * (n + 1)
    is_prime[0] = False
    is_prime[1] = False
    p = 2
    while p * p <= n:
        if is_prime[p]:
            for j in range(p * p, n + 1, p):
                is_prime[j] = False
        p += 1
    count = 0
    for i in range(2, n + 1):
        if is_prime[i]:
            count += 1
    return count


BF_PROG = (
    "+++++++++++++++[>++++++++++++[>++++++++++++++++++++[>+++>++>+++++<<<-]"
    ">.>.>.>[-]<<[>+>+++++++<<-]>.>.<<<<<-]<-]"
)


def brainfuck() -> int:
    n = len(BF_PROG)
    jumps = [0] * n
    stack = []
    for i, ch in enumerate(BF_PROG):
        if ch == "[":
            stack.append(i)
        elif ch == "]":
            j = stack.pop()
            jumps[i] = j
            jumps[j] = i
    tape = [0] * 256
    dp = 0
    ip = 0
    h = 0
    while ip < n:
        ch = BF_PROG[ip]
        if ch == "+":
            tape[dp] = (tape[dp] + 1) & 255
        elif ch == "-":
            tape[dp] = (tape[dp] - 1) & 255
        elif ch == ">":
            dp = (dp + 1) & 255
        elif ch == "<":
            dp = (dp - 1) & 255
        elif ch == ".":
            h = (h * 31 + tape[dp]) % MOD
        elif ch == "[":
            if tape[dp] == 0:
                ip = jumps[ip]
        elif ch == "]":
            if tape[dp] != 0:
                ip = jumps[ip]
        ip += 1
    return h


def measure(name: str, expected: int, work):
    warm = work()
    assert warm == expected, f"checksum mismatch for {name}: {warm} != {expected}"
    samples = []
    for _ in range(5):
        t0 = time.perf_counter()
        res = work()
        dt = (time.perf_counter() - t0) * 1000.0
        assert res == expected, f"checksum mismatch for {name}: {res} != {expected}"
        samples.append(dt)
    samples.sort()
    print(f"BENCH:{name}:{samples[2]:.4f}:{samples[0]:.4f}:{samples[4]:.4f}:{expected}")


if __name__ == "__main__":
    measure("fib_recursive", 2178309, lambda: fib_recursive(32))
    measure("sum_loop", 999899587, lambda: sum_loop(200000))
    measure("adt_eval", 66970, lambda: adt_eval(14))
    measure("struct_update", 506498624, lambda: struct_update(50000))
    measure("list_pipeline", 299980000, lambda: list_pipeline(20000))
    measure("map_aggregate", 200010000, lambda: map_aggregate(20000))
    measure("map_large", 250024993, lambda: map_large(50000, 4096))
    measure("binary_trees", 674478, lambda: binary_trees(12))
    measure("nbody", -169016442, lambda: nbody(10000))
    measure("spectral_norm", 1274206093, lambda: spectral_norm(60))
    measure("fannkuch", 1616022, lambda: fannkuch(8))
    measure("queens", 724, lambda: queens(10))
    measure("sieve", 5133, lambda: sieve(50000))
    measure("brainfuck", 224623230, lambda: brainfuck())

package main

import (
	"fmt"
	"math"
	"sort"
	"time"
)

const mod int64 = 1000000007

type Expr interface{ isExpr() }
type Lit struct{ v int64 }
type Add struct{ a, b Expr }
type Mul struct{ a, b Expr }
type Inc struct{ a Expr }

func (Lit) isExpr() {}
func (Add) isExpr() {}
func (Mul) isExpr() {}
func (Inc) isExpr() {}

type Particle struct {
	x, y, z, vx, vy, vz int64
}

type Tree struct {
	left, right *Tree
}

type Body struct {
	x, y, z, vx, vy, vz, mass float64
}

func fibRecursive(n int64) int64 {
	if n < 2 {
		return n
	}
	return fibRecursive(n-1) + fibRecursive(n-2)
}

func sumLoop(n int64) int64 {
	var acc int64
	for i := int64(0); i < n; i++ {
		acc = (acc + i*3 + 1) % mod
	}
	return acc
}

func buildExpr(depth, seed int64) Expr {
	if depth <= 0 {
		return Lit{v: (seed % 7) + 1}
	}
	switch depth % 3 {
	case 0:
		return Add{a: buildExpr(depth-1, seed*2+1), b: buildExpr(depth-1, seed*2+2)}
	case 1:
		return Inc{a: Add{a: buildExpr(depth-1, seed*2+1), b: buildExpr(depth-1, seed*2+3)}}
	default:
		return Mul{a: buildExpr(depth-1, seed*2+1), b: Lit{v: (seed % 3) + 1}}
	}
}

func evalExpr(e Expr) int64 {
	switch x := e.(type) {
	case Lit:
		return x.v
	case Add:
		return (evalExpr(x.a) + evalExpr(x.b)) % mod
	case Mul:
		return (evalExpr(x.a) * evalExpr(x.b)) % mod
	case Inc:
		return (evalExpr(x.a) + 1) % mod
	default:
		panic("unreachable")
	}
}

func adtEval(depth int64) int64 {
	return evalExpr(buildExpr(depth, 1))
}

func stepParticle(p Particle, i int64) Particle {
	return Particle{
		x:  (p.x + p.vx + i) % mod,
		y:  (p.y + p.vy + i*2) % mod,
		z:  (p.z + p.vz + i*3) % mod,
		vx: (p.vx + 1) % 97,
		vy: (p.vy + 3) % 89,
		vz: (p.vz + 5) % 83,
	}
}

func structUpdate(n int64) int64 {
	p := Particle{x: 1, y: 2, z: 3, vx: 4, vy: 5, vz: 6}
	for i := int64(0); i < n; i++ {
		p = stepParticle(p, i)
	}
	return (p.x + p.y + p.z) % mod
}

func listPipeline(n int64) int64 {
	xs := make([]int64, 0, n)
	for i := int64(0); i < n; i++ {
		xs = append(xs, i)
	}
	evens := make([]int64, 0, n/2)
	for _, x := range xs {
		if x%2 == 0 {
			evens = append(evens, x)
		}
	}
	mapped := make([]int64, len(evens))
	for i, x := range evens {
		mapped[i] = x*3 + 1
	}
	var acc int64
	for _, x := range mapped {
		acc = (acc + x) % mod
	}
	return acc
}

func mapAggregate(n int64) int64 {
	table := make(map[int64]int64, 256)
	for i := int64(0); i < n; i++ {
		k := (i * 17) % 256
		table[k] = (table[k] + i + 1) % mod
	}
	var total int64
	for k := int64(0); k < 256; k++ {
		total = (total + table[k]) % mod
	}
	return total
}

func mapLarge(n, buckets int64) int64 {
	table := make(map[int64]int64)
	for i := int64(0); i < n; i++ {
		k := (i * 4099) % buckets
		table[k] = (table[k] + i + 1) % mod
	}
	var total int64
	for k := int64(0); k < buckets; k++ {
		total = (total + table[k]) % mod
	}
	return total
}

func buildTree(depth int) *Tree {
	if depth <= 0 {
		return nil
	}
	return &Tree{left: buildTree(depth - 1), right: buildTree(depth - 1)}
}

func checkTree(t *Tree) int64 {
	if t == nil {
		return 1
	}
	return 1 + checkTree(t.left) + checkTree(t.right)
}

func binaryTrees(maxDepth int) int64 {
	const minDepth = 4
	stretchCheck := checkTree(buildTree(maxDepth + 1))
	longLived := buildTree(maxDepth)
	var total int64
	for d := minDepth; d <= maxDepth; d += 2 {
		iterations := 1 << (maxDepth - d + minDepth)
		var check int64
		for i := 0; i < iterations; i++ {
			check += checkTree(buildTree(d))
		}
		total += check
	}
	return stretchCheck + total + checkTree(longLived)
}

func nbody(steps int) int64 {
	const pi = 3.141592653589793
	const solarMass = 4.0 * pi * pi
	const daysPerYear = 365.24

	bodies := [5]Body{
		{0, 0, 0, 0, 0, 0, solarMass},
		{
			4.84143144246472090e+00, -1.16032004402742839e+00, -1.03622044471123109e-01,
			1.66007664274403694e-03 * daysPerYear, 7.69901118419740425e-03 * daysPerYear, -6.90460016972063023e-05 * daysPerYear,
			9.54791938424326609e-04 * solarMass,
		},
		{
			8.34336671824457987e+00, 4.12479856412430479e+00, -4.03523417114321381e-01,
			-2.76742510726862411e-03 * daysPerYear, 4.99852801234917238e-03 * daysPerYear, 2.30417297573763929e-05 * daysPerYear,
			2.85885980666130812e-04 * solarMass,
		},
		{
			1.28943695621391310e+01, -1.51111514016986312e+01, -2.23307578892655734e-01,
			2.96460137564761618e-03 * daysPerYear, 2.37847173959480950e-03 * daysPerYear, -2.96589568540237556e-05 * daysPerYear,
			4.36624404335156298e-05 * solarMass,
		},
		{
			1.53796971148509165e+01, -2.59193146099879641e+01, 1.79258772950371181e-01,
			2.68067772490389322e-03 * daysPerYear, 1.62824170038242295e-03 * daysPerYear, -9.51592254519715870e-05 * daysPerYear,
			5.15138902046611451e-05 * solarMass,
		},
	}

	var px, py, pz float64
	for i := 0; i < 5; i++ {
		px += bodies[i].vx * bodies[i].mass
		py += bodies[i].vy * bodies[i].mass
		pz += bodies[i].vz * bodies[i].mass
	}
	bodies[0].vx = -px / solarMass
	bodies[0].vy = -py / solarMass
	bodies[0].vz = -pz / solarMass

	const dt = 0.01
	for step := 0; step < steps; step++ {
		for i := 0; i < 5; i++ {
			for j := i + 1; j < 5; j++ {
				dx := bodies[i].x - bodies[j].x
				dy := bodies[i].y - bodies[j].y
				dz := bodies[i].z - bodies[j].z
				dsq := dx*dx + dy*dy + dz*dz
				mag := dt / (dsq * math.Sqrt(dsq))
				mi := bodies[i].mass
				mj := bodies[j].mass
				bodies[i].vx -= dx * mj * mag
				bodies[i].vy -= dy * mj * mag
				bodies[i].vz -= dz * mj * mag
				bodies[j].vx += dx * mi * mag
				bodies[j].vy += dy * mi * mag
				bodies[j].vz += dz * mi * mag
			}
		}
		for i := 0; i < 5; i++ {
			bodies[i].x += dt * bodies[i].vx
			bodies[i].y += dt * bodies[i].vy
			bodies[i].z += dt * bodies[i].vz
		}
	}

	var e float64
	for i := 0; i < 5; i++ {
		bi := bodies[i]
		e += 0.5 * bi.mass * (bi.vx*bi.vx + bi.vy*bi.vy + bi.vz*bi.vz)
		for j := i + 1; j < 5; j++ {
			bj := bodies[j]
			dx := bi.x - bj.x
			dy := bi.y - bj.y
			dz := bi.z - bj.z
			e -= (bi.mass * bj.mass) / math.Sqrt(dx*dx+dy*dy+dz*dz)
		}
	}
	return int64(math.Floor(e * 1e9))
}

func evalA(i, j int) float64 {
	ij := i + j
	return 1.0 / float64((ij*(ij+1))/2+i+1)
}

func evalATimesU(n int, u []float64) []float64 {
	v := make([]float64, n)
	for i := 0; i < n; i++ {
		var sum float64
		for j := 0; j < n; j++ {
			sum += evalA(i, j) * u[j]
		}
		v[i] = sum
	}
	return v
}

func evalAtTimesU(n int, u []float64) []float64 {
	v := make([]float64, n)
	for i := 0; i < n; i++ {
		var sum float64
		for j := 0; j < n; j++ {
			sum += evalA(j, i) * u[j]
		}
		v[i] = sum
	}
	return v
}

func spectralNorm(n int) int64 {
	u := make([]float64, n)
	for i := range u {
		u[i] = 1.0
	}
	var v []float64
	for iter := 0; iter < 10; iter++ {
		v = evalAtTimesU(n, evalATimesU(n, u))
		u = evalAtTimesU(n, evalATimesU(n, v))
	}
	var vBv, vv float64
	for i := 0; i < n; i++ {
		vBv += u[i] * v[i]
		vv += v[i] * v[i]
	}
	return int64(math.Floor(math.Sqrt(vBv/vv) * 1e9))
}

func fannkuch(n int) int64 {
	perm := make([]int, n)
	perm1 := make([]int, n)
	count := make([]int, n)
	for i := 0; i < n; i++ {
		perm1[i] = i
	}
	var maxFlips, checksum, permCount int64
	r := n
	for {
		for r != 1 {
			count[r-1] = r
			r--
		}
		copy(perm, perm1)
		var flips int64
		for {
			k := perm[0]
			if k == 0 {
				break
			}
			k2 := (k + 1) / 2
			for i := 0; i < k2; i++ {
				perm[i], perm[k-i] = perm[k-i], perm[i]
			}
			flips++
		}
		if flips > maxFlips {
			maxFlips = flips
		}
		if permCount%2 == 0 {
			checksum += flips
		} else {
			checksum -= flips
		}
		for {
			if r == n {
				return checksum*1000 + maxFlips
			}
			perm0 := perm1[0]
			for i := 0; i < r; i++ {
				perm1[i] = perm1[i+1]
			}
			perm1[r] = perm0
			count[r]--
			if count[r] > 0 {
				break
			}
			r++
		}
		permCount++
	}
}

func placeQueen(n, c int, freeRows, freeMaxs, freeMins []bool) int64 {
	if c == n {
		return 1
	}
	var total int64
	for r := 0; r < n; r++ {
		d1 := c + r
		d2 := c + n - 1 - r
		if freeRows[r] && freeMaxs[d1] && freeMins[d2] {
			freeRows[r] = false
			freeMaxs[d1] = false
			freeMins[d2] = false
			total += placeQueen(n, c+1, freeRows, freeMaxs, freeMins)
			freeRows[r] = true
			freeMaxs[d1] = true
			freeMins[d2] = true
		}
	}
	return total
}

func queens(n int) int64 {
	freeRows := make([]bool, n)
	freeMaxs := make([]bool, 2*n)
	freeMins := make([]bool, 2*n)
	for i := range freeRows {
		freeRows[i] = true
	}
	for i := range freeMaxs {
		freeMaxs[i] = true
		freeMins[i] = true
	}
	return placeQueen(n, 0, freeRows, freeMaxs, freeMins)
}

func sieve(n int) int64 {
	isPrime := make([]bool, n+1)
	for i := 2; i <= n; i++ {
		isPrime[i] = true
	}
	for p := 2; p*p <= n; p++ {
		if isPrime[p] {
			for j := p * p; j <= n; j += p {
				isPrime[j] = false
			}
		}
	}
	var count int64
	for i := 2; i <= n; i++ {
		if isPrime[i] {
			count++
		}
	}
	return count
}

const bfProg = "+++++++++++++++[>++++++++++++[>++++++++++++++++++++[>+++>++>+++++<<<-]>.>.>.>[-]<<[>+>+++++++<<-]>.>.<<<<<-]<-]"

func brainfuck() int64 {
	n := len(bfProg)
	jumps := make([]int, n)
	stack := make([]int, 0, 16)
	for i := 0; i < n; i++ {
		if bfProg[i] == '[' {
			stack = append(stack, i)
		} else if bfProg[i] == ']' {
			j := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			jumps[i] = j
			jumps[j] = i
		}
	}
	var tape [256]byte
	dp := 0
	ip := 0
	var h int64
	for ip < n {
		switch bfProg[ip] {
		case '+':
			tape[dp]++
		case '-':
			tape[dp]--
		case '>':
			dp = (dp + 1) & 255
		case '<':
			dp = (dp - 1) & 255
		case '.':
			h = (h*31 + int64(tape[dp])) % mod
		case '[':
			if tape[dp] == 0 {
				ip = jumps[ip]
			}
		case ']':
			if tape[dp] != 0 {
				ip = jumps[ip]
			}
		}
		ip++
	}
	return h
}

func measure(name string, expected int64, work func() int64) {
	if got := work(); got != expected {
		panic(fmt.Sprintf("checksum mismatch for %s: %d != %d", name, got, expected))
	}
	samples := make([]float64, 5)
	for i := 0; i < 5; i++ {
		t0 := time.Now()
		got := work()
		dt := float64(time.Since(t0).Nanoseconds()) / 1e6
		if got != expected {
			panic(fmt.Sprintf("checksum mismatch for %s: %d != %d", name, got, expected))
		}
		samples[i] = dt
	}
	sort.Float64s(samples)
	fmt.Printf("BENCH:%s:%.4f:%.4f:%.4f:%d\n", name, samples[2], samples[0], samples[4], expected)
}

func main() {
	measure("fib_recursive", 2178309, func() int64 { return fibRecursive(32) })
	measure("sum_loop", 999899587, func() int64 { return sumLoop(200000) })
	measure("adt_eval", 66970, func() int64 { return adtEval(14) })
	measure("struct_update", 506498624, func() int64 { return structUpdate(50000) })
	measure("list_pipeline", 299980000, func() int64 { return listPipeline(20000) })
	measure("map_aggregate", 200010000, func() int64 { return mapAggregate(20000) })
	measure("map_large", 250024993, func() int64 { return mapLarge(50000, 4096) })
	measure("binary_trees", 674478, func() int64 { return binaryTrees(12) })
	measure("nbody", -169016442, func() int64 { return nbody(10000) })
	measure("spectral_norm", 1274206093, func() int64 { return spectralNorm(60) })
	measure("fannkuch", 1616022, func() int64 { return fannkuch(8) })
	measure("queens", 724, func() int64 { return queens(10) })
	measure("sieve", 5133, func() int64 { return sieve(50000) })
	measure("brainfuck", 224623230, func() int64 { return brainfuck() })
}

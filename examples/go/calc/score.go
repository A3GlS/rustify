package calc

func Score(n int, offset int) int {
	sum := 0
	for k := 0; k < 200; k++ {
		sum += (n + k + offset) % 7
	}
	return sum
}

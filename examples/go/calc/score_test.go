package calc

import "testing"

var Sink int

func BenchmarkScore(b *testing.B) {
	for i := 0; i < b.N; i++ {
		Sink = Score(i, 1)
	}
}

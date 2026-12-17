package main

import (
	"example.com/score/calc"
	"fmt"
)

func main() {
	x := 0
	for i := 0; i < 2500000; i++ {
		x += calc.Score(i, 1)
	}
	fmt.Println(x)
}

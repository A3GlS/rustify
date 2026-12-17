def score(s: str) -> int:
    total = 0
    for ch in s:
        total += ord(ch) % 7
    return total

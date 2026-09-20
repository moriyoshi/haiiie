# Embedded process, mutation and reopen against an independent full sort.
p = embedded_start("embedded", 64)
rows = [(4, 0), (8, 1), (12, 255), (65541, 128)]
assert put(p, 4, 0, 7) == "OK"
assert put(p, 8, 1, None) == "OK"
assert put(p, 12, 255, 7) == "OK"
assert put(p, 65541, 128, None) == "OK"
assert count(p) == 4
assert search(p, 3, 6, None) == oracle(rows, 3, 6, None)
assert search(p, 3, 4, 7) == oracle(rows, 3, 4, [4, 12])
delete(p, 8)
rows = [(4, 0), (12, 255), (65541, 128)]
assert search(p, 3, 4, None) == oracle(rows, 3, 4, None)
assert put(p, 8, 2, None) == "OK"
rows = [(4, 0), (8, 2), (12, 255), (65541, 128)]
stop(p)
restart(p)
assert count(p) == 4
assert search(p, 3, 6, None) == oracle(rows, 3, 6, None)
assert search(p, 3, 4, 7) == oracle(rows, 3, 4, [4, 12])

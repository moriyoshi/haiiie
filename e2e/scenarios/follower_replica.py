# A following replica serves exact local reads and rejects writes.
leader = leader_start("leader")
writer = peer_start("writer", leader, 64)
rows = [(4, 0), (8, 1), (12, 255)]
assert put(writer, 4, 0, 7) == "OK"
assert put(writer, 8, 1, None) == "OK"
assert put(writer, 12, 255, 7) == "OK"
assert search(writer, 3, 4, 7) == oracle(rows, 3, 4, [4, 12])
follower = follower_start("follower", leader)
# /readyz can succeed before bootstrap opens the DB. peer_start must retry.
reader = peer_start("reader", follower, 0)
assert count(reader) == 3
assert search(reader, 3, 4, None) == oracle(rows, 3, 4, None)
assert search(reader, 3, 4, 7) == oracle(rows, 3, 4, [4, 12])
assert put_status(reader, 99, 0, None) == "FailedPrecondition"
assert count(reader) == 3
assert put(writer, 16, 2, 7) == "OK"
rows = [(4, 0), (8, 1), (12, 255), (16, 2)]
wait_count(reader, 4)
assert search(reader, 3, 5, None) == oracle(rows, 3, 5, None)
assert search(reader, 3, 5, 7) == oracle(rows, 3, 5, [4, 12, 16])

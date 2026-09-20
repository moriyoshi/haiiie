# A stopped follower reuses its directory and catches up on reopening.
leader = leader_start("leader")
writer = peer_start("writer", leader, 64)
assert put(writer, 2, 0, None) == "OK"
assert put(writer, 5, 255, None) == "OK"
follower = follower_start("follower", leader)
reader = peer_start("reader", follower, 0)
rows = [(2, 0), (5, 255)]
assert search(reader, 3, 4, None) == oracle(rows, 3, 4, None)
stop(reader)
stop(follower)
assert put(writer, 9, 1, None) == "OK"
restart(follower)
restart(reader)
wait_count(reader, 3)
rows = [(2, 0), (5, 255), (9, 1)]
assert search(reader, 3, 4, None) == oracle(rows, 3, 4, None)

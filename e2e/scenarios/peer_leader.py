# yesnod alone owns the directory; haiiied commits over the peer socket.
owner = leader_start("leader")
peer = peer_start("leader-peer", owner, 64)
rows = [(3, 0), (9, 255), (65539, 128)]
assert put(peer, 3, 0, None) == "OK"
assert put(peer, 9, 255, None) == "OK"
assert put(peer, 65539, 128, None) == "OK"
assert search(peer, 1, 5, None) == oracle(rows, 1, 5, None)
stop(peer)
stop(owner)
restart(owner)
restart(peer)
assert count(peer) == 3
assert search(peer, 1, 5, None) == oracle(rows, 1, 5, None)

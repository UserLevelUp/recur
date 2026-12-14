<!-- recur-trace-v1
defines: main.release.security_029.guide
consumer: main.release.security_029
consumer: main.release.security_029.review
consumer: main.release.security_029.baseline
consumer: main.release.security_029.prediction
-->
# Security review for 0.2.9

artifact.type = warp
warp.id = main.release.security-029
warp.uuid = 01a275d4-950d-762c-a57d-60f30da3c59c
warp.map = warps/main.release.security-029.warp-map.json
goals.now = Reduce dependency and local file risks while preserving normal CLI behavior.
pull.first = read warps/main.release.security-029.contract.md
pull.then = compare warps/main.release.security-029.initial.current.md with warps/main.release.security-029.final.predicted.md
verify = recur warp show main.release.security-029 --json
observed.state = complete

Read the [verification report](main.release.security-029.verification.current.md) for measured results, limitations and the outstanding vendor review.

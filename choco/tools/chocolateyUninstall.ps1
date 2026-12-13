$ErrorActionPreference = 'Stop'

foreach ($binary in @('recur-git', 'recur-lang', 'recur-reveal', 'recur-trace-id', 'recur-version', 'recur-warp', 'recur-watch')) {
    Uninstall-BinFile -Name $binary
}

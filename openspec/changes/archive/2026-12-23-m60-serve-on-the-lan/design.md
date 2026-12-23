# Design — m60-serve-on-the-lan

## One listener faces the network

uvicorn and the Next server stay on `127.0.0.1`; only nginx binds `HOST:PORT` and proxies. A
`--host` beyond loopback therefore adds one surface, not three. The value must be an IPv4
literal: nginx resolves a hostname at startup, so a name would make the bind depend on DNS.

## Guards are assertions, not warnings

`authMode = "open"` serves the library to whoever reaches the port; `authSetupEnabled = true`
with no account lets the first visitor claim the administrator account. Binding beyond
loopback under either is refused at eval time (assertions in the module), so a config cannot
accidentally expose either. Loopback under `open` — the default — is not refused.

## Firewall

WSL's Hyper-V firewall defaults to Block for inbound; `AllowHostPolicyMerge` is true here, so
one host rule scoped to `LocalSubnet` is the documented step. In NAT mode a NAT-mode user adds
`netsh interface portproxy`; mirrored mode shares the LAN address already.

## Not done

No TLS: a certificate the phone trusts is a larger piece than this; camera preview needs a
secure context and is out of scope.

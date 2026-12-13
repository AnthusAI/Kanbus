# Console ports on the maintainer's machine

Each project checkout must have a unique `console_port` in `.kanbus.yml`. Do not leave it unset (defaults to 5174 and collides across repos).

| Project | `console_port` |
| --- | --- |
| Kanbus | 4242 (collides with Primus 4242 — only one kbsc on 4242 at a time) |
| Tactus | 4244 |
| Biblicus | 4245 |
| Papyrus | 4246 |
| Anth.us newsroom pod (`Papyrus/pods/anthus-blog`) | 4247 |
| Virtuus | 4451 |

Start kbsc for the repo you are dogfooding, then capture with `kbs console screenshot` from that repo root (or set `CONSOLE_PORT` to match).

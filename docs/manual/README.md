# The manual

One file for each people: how it plays. `viewer/build.mjs` puts them on the web page (`viewer/dist`).

- `## English title | Dansk titel` begins a section; lines with `en:` and `da:` are its paragraphs.
- Never write a number or a name of the game by hand. Write `{mule}` for a name (it becomes a link), `{mule.salt}` for any field of
  `crates/sg-rules/examples/codex.rs`, `{ability.Hook}`, `{upgrade.deep_tide}`, `{focus.Ward}` or `{age.2}` for their names, `{tide.high}`
  for the seconds. The build stops at anything it doesn't know.
- Say nothing about numbers that stand only inside a lane's code.

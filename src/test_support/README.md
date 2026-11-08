# Historical offscreen regressions

These files preserve the original pixel-renderer and close-adapter regression checks.
All are reachable only through `#[cfg(test)]` modules; no launcher, minifb dependency,
or production frontend is present. Shared actions, translations, settings, score
geometry and PNG asset bytes live in the normal modules and are imported here.

The fixtures do not open a window. Existing tests still exercise the actual shared
App, PGN/FEN, training and mocked UCI state; their pixel checks remain historical
coverage and do not establish GPUI visual acceptance. The GPUI Entity/adapter tests
and manual RC verification provide the corresponding native evidence.

Do not copy business rules into this directory or add a legacy runtime feature.

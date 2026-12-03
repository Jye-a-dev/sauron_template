## Summary

<!-- Describe what this PR changes and why. -->

## Checklist

- [ ] `npm run type-check` passes (`cargo check --target wasm32-unknown-unknown` & `tsc --noEmit`)
- [ ] `npm run lint` passes (`cargo clippy -- -D warnings` & `eslint`)
- [ ] `npm run format` applied (`cargo fmt` & `prettier`)
- [ ] `npm run build` succeeds without warnings or errors
- [ ] No secrets or `.env` files committed

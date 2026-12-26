# Playwright E2E & WCAG 2.2 AA Accessibility Suite

Verifies all `adoreka-kit` pillars, the 32-primitive upstream parity harness (`#/harness`), and a full-sweep Light & Dark `@axe-core/playwright` (`wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`) scan across every documentation route.

## Run Locally

```bash
# 1. Build the preview web bundle once
cd ../preview
dx bundle --web

# 2. Install Playwright and run the suite
cd ../playwright
npm ci
npx playwright install chromium
npm test
```

Targeted runs:

- `npm run test:a11y` — Full-sweep Light & Dark Axe-Core WCAG 2.2 AA checks
- `npm run test:parity` — 32-primitive upstream WAI-ARIA & keyboard parity harness
- `npm run test:pillars` — Live interactive flows across UI, Data Grid, and reduced motion

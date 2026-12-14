# Brand identity

AlphaForge's visual language is the **CowBot brand identity system**.

|                    |                                                              |
| ------------------ | ------------------------------------------------------------ |
| Source repository  | <https://github.com/BerryUIKI/CowBot-Brand-Identity>         |
| Version adopted    | 1.1.0 (2026-12-11)                                           |
| Token source       | `design-tokens/tokens.css`, `colors.json`, `typography.json` |
| Product token file | `apps/desktop/src/styles/brand-tokens.css`                   |
| Semantic mapping   | `apps/desktop/src/styles/globals.css`                        |
| Asset provenance   | [`assets/brand/README.md`](../assets/brand/README.md)        |

This page records **which specification value became which token**, so a future
change can be traced back to the brand repository instead of to someone's taste.

The brand is copied, never depended on. No build or runtime step fetches the
brand repository.

---

## 1. What is adopted and what is not

**Adopted:** the colour palette and its contrast pairs, the three type voices and
their script tails, the product and editorial type scales, the spacing and radius
scales, the motion durations, the logo and icon usage rules, the light/dark
pairing, and the voice and tone.

**Not adopted:** the product name and the naming vocabulary. AlphaForge keeps its
own name, its own domain terms (thesis, evidence, portfolio, research project),
and its own tagline wording. The CowBot wordmark is CowBot artwork and is never
used as AlphaForge's logo; the approved cow **mark** is used as the identity
device, with the product name set in the brand's serif voice.

---

## 2. Colour mapping

Every value is a brand token. The product never hard-codes a hex in a component.

### Anchors

| Brand value     | Token             | Product use                                         |
| --------------- | ----------------- | --------------------------------------------------- |
| Ink `#272622`   | `--cb-ink-base`   | Dark canvas, primary text on Paper                  |
| Paper `#F0EEE7` | `--cb-paper-base` | Light canvas, primary text on Ink                   |
| Brass `#C9A66B` | `--cb-brass-500`  | The single accent: primary action, focus, live work |

### Semantic surfaces and text

| Brand token      | Light     | Dark      | Product token                       |
| ---------------- | --------- | --------- | ----------------------------------- |
| `bg.canvas`      | `#F0EEE7` | `#272622` | `--background`                      |
| `bg.panel`       | `#F6F4EE` | `#242320` | `--card`                            |
| `bg.raised`      | `#FAF8F3` | `#2E2C27` | `--muted`, `--secondary`            |
| `bg.hover`       | `#E7E3D7` | `#35322C` | `--accent`                          |
| `bg.sunken`      | `#D9D4C7` | `#1B1A17` | input wells                         |
| `text.primary`   | `#272622` | `#F0EEE7` | `--foreground`, `--card-foreground` |
| `text.secondary` | `#5C574E` | `#B8B3A7` | secondary copy                      |
| `text.tertiary`  | `#6B6559` | `#948E82` | `--muted-foreground`                |
| `text.disabled`  | `#847F73` | `#847F73` | disabled and non-text only          |
| `text.on-accent` | `#1B1A17` | `#1B1A17` | `--primary-foreground`              |
| `border.rule`    | 12% Ink   | 10% Paper | `--border`, `--input`               |
| `border.focus`   | `#7A5F2F` | `#C9A66B` | `--ring`                            |
| `accent.base`    | `#C9A66B` | `#C9A66B` | `--primary`                         |

### Status

Status carries meaning, never decoration, and never borrows a second accent.

| Meaning             | Token                 | Light       | Dark        |
| ------------------- | --------------------- | ----------- | ----------- |
| Success, settled    | `--color-success`     | `#58694C`   | `#9AA88F`   |
| Caution             | `--color-warning`     | `#7A5F2F`   | `#C9A66B`   |
| Risk, stop          | `--color-destructive` | `#8A4B3C`   | `#D0907F`   |
| Information, cached | `--color-info`        | `#4C667F`   | `#8FA3B8`   |
| Gain                | `--market-positive`   | success     | success     |
| Loss                | `--market-negative`   | destructive | destructive |

The gain/loss colours follow the success/danger pair rather than introducing two
new hues. `data-market-colors="china"` swaps only those two, so a red-up market
does not repaint anything else.

### Identity spectrum and charts

`--chart-1` … `--chart-8` map to the brand's eight-hue identity spectrum in its
documented order (Brass, Sage, Clay, Slate, Mauve, Teal, Wheat, Taupe). They are
used for chart series, agents, and people — never for status. Every chart also
carries a legend, so colour is never the only key.

### Ratios from the brand

Text clears 4.5:1; UI boundaries clear 3:1. These are the pairs the product relies
on, at the values the brand publishes:

| Pair                          | Light   | Dark    |
| ----------------------------- | ------- | ------- |
| Primary text on canvas        | 13.05:1 | 13.05:1 |
| Secondary text on canvas      | 6.18:1  | 7.24:1  |
| Tertiary text on canvas       | 4.98:1  | 4.65:1  |
| Accent text on canvas         | 5.16:1  | 6.60:1  |
| Success text on canvas        | 5.11:1  | 6.04:1  |
| Danger text on canvas         | 5.74:1  | 5.75:1  |
| Info text on canvas           | 5.15:1  | 5.84:1  |
| Primary button label on brass | 7.58:1  | 7.58:1  |

Brass 500 on Paper is 1.98:1 and is therefore never text on Paper; on the light
theme the accent text resolves to Brass 700 `#7A5F2F`. A brass-filled primary
button on Paper carries a 1 px Brass 700 border so its boundary clears 3:1.

---

## 3. Typography

Three voices, no webfonts, no `@font-face`. The interface renders offline on first
launch.

| Voice                | Stack                                         | Token                                          | Product use                                               |
| -------------------- | --------------------------------------------- | ---------------------------------------------- | --------------------------------------------------------- |
| Serif — who and what | Iowan Old Style → Palatino → Georgia          | `--font-serif`, `.type-heading`, `.type-title` | Page and section headings, empty states, the product name |
| Sans — do and how    | Segoe UI Variable Text → Segoe UI → system-ui | `--font-sans`                                  | Interface, body copy, buttons, labels                     |
| Mono — evidence      | Cascadia Code → SF Mono → Consolas            | `--font-mono`, `.type-evidence`                | Paths, commands, token counts, numeric tables             |

The serif is never set on a button, an input, or a table cell. Uppercase micro
labels use `.type-label` (11 px, 600, `0.08em` tracking) and appear as one per view
at most.

### Scale

Product steps are functional, not geometric: **10 / 11 / 12 / 13 / 14 / 16 / 19 /
24 px**. 13 px is the default body. The editorial steps (**26 / 42 / 68 / 110 px**)
belong to documentation and marketing, not the product.

### Scripts

The interface ships Simplified Chinese and English (`zh-CN` and `en`; the default
locale is `zh-CN`). `LocaleProvider` sets `<html lang>`, and the brand's `:lang()`
rules then resolve `--cb-font-sans-active`, `--cb-font-serif-active`, and
`--cb-font-mono-active` to a stack with the Chinese script tail appended.

- The serif has no Chinese companion. In `zh-CN` the serif voice resolves to the
  script sans at bold weight. That is the correct rendering of the same voice; a
  synthesised serif is forbidden.
- Sizes do not change by locale. Leading does: body 1.7 and display 1.25 in
  Chinese, against 1.45 and 1.12 in Latin.
- Micro labels drop uppercase and tracking in Chinese, because the script has no
  case.

Nothing branches on locale in JavaScript.

---

## 4. Space, radius, motion

- **Spacing scale:** `0 2 4 6 8 10 12 14 16 20 24 32 40 48 64 80 96` px.
- **Radius scale:** `4 6 7 8 10 11 16 full` → `rounded-xs`, `rounded-sm`,
  `rounded-control` (7), `rounded-md` (8), `rounded-panel` (10), `rounded-composer`
  (11), `rounded-xl` (16). The 7 px control inside a 10 px panel is optical and
  deliberate.
- **Motion:** 90 / 140 / 180 / 240 / 320 ms with `cubic-bezier(0.2, 0, 0, 1)`. No
  bounce, no spring, no logo animation. `prefers-reduced-motion` collapses every
  duration to zero while leaving the textual state visible.

---

## 5. Logo and icon usage

The approved files live in [`assets/brand/`](../assets/brand/) and
`apps/desktop/src/assets/brand/`.

| Where                | Variant                                          | Size                                |
| -------------------- | ------------------------------------------------ | ----------------------------------- |
| Sidebar header       | `cowbot-mark` / `-dark`                          | 24 px (the mark's documented floor) |
| Window title bar     | `cowbot-mark` / `-dark` beside the name in serif | 16 px                               |
| App icon and favicon | `icon-1024.png`, `favicon.ico`                   | generated set                       |
| README header        | generated banner using the mark                  | 960 px wide                         |

Rules that apply without exception:

- Clear space is half the mark's height.
- The mark is one colour. Swap the file for the theme; never edit a fill.
- Never stretch, rotate, recolour, crop, add a shadow or glow, or animate it.
- Never separate the spark from the mark, and never place a second spark beside it.
- The cow is a face, not a mascot: no accessories, expressions, or extra poses.

---

## 6. Voice

These come from the brand's voice section and are binding for product copy and
documentation.

- Lead with the outcome or the state, then name the consequence.
- Second person, active voice, sentence case, one idea per sentence.
- Use numbers where a number exists.
- State a limit in the same voice as a feature.
- No exclamation marks, no emoji, no fake urgency, no hype vocabulary —
  "revolutionary", "seamless", "effortless", "supercharge".
- Product name is **AlphaForge**, one word, two capitals.

An error states what failed, what did not happen, and what to do next. An approval
surface states the action, the risk, the evidence, the decision, and the
consequence.

---

## 7. Product boundary, restated

The brand's chromatic grammar makes one product promise legible: brass marks
action and live work, Sage marks settled, Clay marks risk and stop. AlphaForge
never executes a trade and never lets an agent make or execute an investment
decision. Nothing in the visual language changes that: an agent's work appears as
proposed, reviewable, and attributed, and the decision is always the user's.

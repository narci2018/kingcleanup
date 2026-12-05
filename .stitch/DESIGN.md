# Design System: Krokiet - Czkawka Desktop Redesign

**Project ID:** 13615247358910268603

## 1. Visual Theme & Atmosphere

A precise, calm, premium desktop utility interface for file cleanup and analysis. The atmosphere is professional and trustworthy - like a well-made instrument panel: dense enough for power users, clear enough for first-time cleanup tasks. No decorative noise, no dashboard-template clichés.

**Configuration:** Creativity 6, Density 6, Variance 5, Motion 4.

The visual language balances information density with breathing room. Surfaces are layered quietly through subtle tonal shifts and soft borders, not heavy shadows. The primary accent is used sparingly for active navigation, primary actions, focus, and key status - never as decoration. Destructive actions are visually distinct and always feel deliberate.

## 2. Color Palette & Roles

### Dark Theme (Default)
- **Graphite Canvas** (#11151B) - Main application background; deep cool-neutral, never pure black.
- **Slate Surface** (#181E27) - Primary panels, table area, sidebar background.
- **Raised Surface** (#1F2732) - Cards, inspector, popups, elevated controls.
- **Muted Header** (#151B23) - Table headers, secondary bars, subtle inset areas.
- **Soft Border** (rgba(255,255,255,0.08)) - Default borders, dividers, panel separation.
- **Strong Border** (rgba(255,255,255,0.16)) - Active/focused container borders.
- **Primary Text** (#F3F7FB) - Main labels, values, headings.
- **Secondary Text** (#B8C4D1) - Supporting labels, metadata, descriptions.
- **Muted Text** (#8796A7) - Hints, placeholders, disabled-but-readable text.
- **Signal Blue** (#4F8CFF) - Primary accent for scan CTA, active nav, focus rings, selected states. Used sparingly.
- **Signal Blue Soft** (rgba(79,140,255,0.14)) - Selected row/background tint, subtle active highlights.
- **Success Green** (#3CCB7F) - Completed scans, safe outcomes, positive status.
- **Caution Amber** (#F5B454) - Warnings, move-to-trash, attention-needed states.
- **Danger Red** (#FF6B6B) - Errors, destructive actions, failed operations.
- **Info Cyan** (#7CC4FF) - Informational badges, helper status.

### Light Theme
- **Cloud Canvas** (#F5F7FA) - Main application background.
- **Pure Surface** (#FFFFFF) - Primary panels and content areas.
- **Muted Surface** (#EDF3F8) - Headers, secondary bars.
- **Soft Border** (rgba(15,23,36,0.08)) - Default borders/dividers.
- **Primary Text** (#182230) - Main text.
- **Secondary Text** (#526273) - Supporting text.
- **Signal Blue** (#2F6FED) - Primary accent.
- **Danger Red** (#E5484D) - Destructive/error.

## 3. Typography Rules

- **Display/Headlines:** "Geist", "SF Pro Display", "Segoe UI Variable Display", sans-serif - semibold, tight tracking, clear hierarchy. Used for page titles and major section headers only.
- **Body/UI:** "Geist", "SF Pro Text", "Segoe UI Variable Text", "Noto Sans", sans-serif - regular/medium, comfortable line height for dense desktop UI.
- **Data/Paths/Hashes:** "Geist Mono", "Cascadia Mono", "JetBrains Mono", monospace - for file paths, sizes, hashes, timestamps, technical metadata where alignment and scanability matter.
- **Scale:** Page title 22/28 semibold; section 16/22 semibold; body 13/18 regular; label 12/16 medium; caption/meta 11/14 medium.
- **Rules:** No Inter as the primary premium display choice. No decorative script. No oversized hero typography in utility screens. Body text never below 12px on desktop.

## 4. Component Stylings

* **Buttons:** Rounded corners (8px radius). Primary: Signal Blue fill, white text, subtle hover brighten, pressed darken. Secondary: Raised Surface fill with Soft Border. Tertiary: transparent with hover tint. Danger: Danger Red fill or outlined red for destructive confirmation; never default primary. Minimum desktop height 32px.
* **Navigation Rail:** Left vertical rail with grouped tools. Active item has Signal Blue Soft background, 3px left indicator bar, Primary Text. Hover uses subtle surface tint. Collapsed state shows icon-only with tooltip.
* **Tables / Result Lists:** Virtualized rows with clear hover/selected/focused states. Group header rows are muted and structured, showing count/size summary. Checkboxes visible and aligned. Column headers sticky with sort indicator. Long paths truncate with ellipsis and tooltip.
* **Cards / Panels:** Rounded corners (12px radius). Raised Surface background, Soft Border 1px. No heavy drop shadows; use tonal separation.
* **Inputs / Selects:** 32px height, 8px radius, Raised Surface fill, Soft Border. Focus ring: 2px Signal Blue outside/inside with accessible contrast. Labels above or inline consistently per context.
* **Popups / Dialogs:** Rounded corners (16px radius), Raised Surface, Soft Border, subtle backdrop dim. Clear title, concise body, footer with aligned actions. Destructive dialogs include affected count and consequence.
* **Progress / Status:** Structured progress card with stage label, counts, percentage, elapsed time, and cancel action. Success/warn/error states use semantic colors plus icon/text.
* **Preview / Inspector:** Right-side resizable panel with image preview, metadata key-values, and contextual actions. Empty state explains how to preview.

## 5. Layout Principles

- **Desktop-first utility grid:** Left rail (collapsible) + top command bar + main content + optional right inspector + bottom status drawer.
- **Primary action clarity:** Scan/Stop is the dominant command in the top command bar; secondary actions grouped by intent (Select, Organize, Remove, Tool-specific).
- **Information density with structure:** Dense tables are allowed, but spacing, alignment, and grouping must keep scanning effortless.
- **No overlapping content layers:** Panels, popups, and inspectors occupy clear spatial zones.
- **Responsive desktop behavior:** Supports narrow and wide windows; side panels collapse; bottom drawer can hide; table remains usable.

## 6. Motion & Interaction

- **Motion intent 4/10:** Subtle, functional, fast. 120ms hover, 180ms panel transitions, 240ms modal entry.
- **No bouncy or theatrical animation** for file operations. Motion communicates state change, not personality.
- **Focus always visible** in dark and light themes.
- **Reduced motion:** respect system/user preference; disable non-essential transitions.

## 7. Anti-Patterns (Banned)

- No generic AI dashboard template with purple gradients and glowing cards.
- No glassmorphism overload, no neon glows, no decorative gradient backgrounds.
- No pure black (#000000) as primary canvas.
- No emoji as UI icons. No inconsistent icon styles.
- No hidden destructive actions without confirmation.
- No color-only status indicators.
- No cramped action bars with unlabeled icon chaos.
- No hardcoded product branding inconsistencies (use Krokiet/Czkawka identity consistently).
- No fake data/metrics in design mockups. Use realistic file-cleanup placeholders.

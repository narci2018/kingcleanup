# Czkawka / Krokiet GUI Redesign - Design System

> Status: **Implemented (Slint code aligned with Stitch design system)**.
> Source of truth: `.stitch/DESIGN.md` (Stitch design system asset `d8f42e7a30ae4ccd9b124762e4100732`, project `13615247358910268603`). Screenshots of generated reference screens in `.stitch/designs/`.
> This document records the design baseline and the Slint implementation mapping.

## 0. Implementation Status (2026-12-03)

| Area | Files | Status |
|---|---|---|
| Semantic color tokens (bg/surface/border/text/accent/status, radius, spacing) | `krokiet/ui/globals/color_palette.slint` | Done |
| Type scale (h1/h2/h3/body/caption/micro, weights, families) | `krokiet/ui/globals/fonts.slint` | Done |
| Navigation rail active state (accent soft bg + 3px left bar + text hierarchy) | `krokiet/ui/screens/left_side_panel.slint` | Done |
| Results table row states (radius, header/row text colors) | `krokiet/ui/components/selectable_tree_view.slint` | Done |
| Popup system (16px radius, 1px subtle border, title/footer hierarchy) | `krokiet/ui/components/popup_base.slint` | Done |
| Scan primary CTA (primary style, 32px height, unified spacing) | `krokiet/ui/screens/action_buttons.slint` | Done |
| Simple Mode task cards (12px radius, accent selection, no emoji icons) | `krokiet/ui/screens/simple_mode.slint` | Done |
| Settings section headers (h2 + primary text) | `krokiet/ui/screens/settings_list.slint` | Done |
| Brand fix (KingCleanUp -> Krokiet) | `krokiet/ui/main_window.slint` | Done |
| Command bar / bottom drawer IA restructure | `main_window.slint`, `bottom_panel.slint` | Not started |
| Right inspector panel | `components/preview.slint` | Not started |
| Destructive dialog danger variant (red title/border on delete & action-confirm) | `popup_base.slint`, `popup_delete.slint`, `popup_action_confirm.slint` | Done |
| Focus ring / keyboard audit | all | Not started (fluent/material std-widgets provide built-in focus rings) |


## 1. Design Intent

### Product positioning
Czkawka is a fast, privacy-respecting, cross-platform file cleanup toolkit. Krokiet is its primary desktop GUI: a professional utility for scanning, reviewing, and safely acting on unwanted files.

### Design direction
**Premium Utility Desktop / Modern SaaS-adjacent desktop application** - calm, precise, trustworthy, high-density but breathable. The UI should feel like a professional maintenance instrument, not a generic AI dashboard.

### Experience goals
- **Trust first**: destructive actions are explicit, reversible where possible, and clearly explained.
- **Scan-to-action clarity**: users always know what tool is active, what is selected, what will happen, and what happened.
- **High information density without clutter**: file lists remain readable and efficient.
- **Cross-platform consistency**: same mental model on Windows, macOS, Linux.
- **Accessible by default**: keyboard, contrast, focus, reduced motion, screen-reader-friendly semantics where Slint allows.

## 2. Visual Audit - Current Krokiet UI

### Observed strengths (from source)
- Clear functional separation: left tool rail, main results area, action bar, bottom directories/errors panel (`krokiet/ui/main_window.slint`).
- Existing design token beginnings: `ColorPalette`, `FontSizes`, `GuiState`, `Settings` globals.
- Slint architecture is modular: screens, components, popups, globals are separated.
- Preview panel, compare overlay, disk usage, simple mode, and tool-specific popups already exist.
- `SelectableTableView`/ListView model is used for results - good performance direction.

### Key issues to fix
- **Brand inconsistency**: main window footer hardcodes `KingCleanUp\n12.0.2` (`main_window.slint`), conflicting with Krokiet/Czkawka identity.
- **Visual hierarchy is flat**: left panel, action bar, and bottom panel compete; primary action (Scan) is not sufficiently dominant.
- **Token system is incomplete**: `ColorPalette` has useful colors but lacks semantic roles (surface/raised/overlay/success/warn/info), elevation scale, spacing scale, radius scale, motion tokens.
- **Dense utility styling feels dated**: small fixed button heights, icon-only toggles with low affordance, split panels with weak separation.
- **Action bar overload**: many buttons appear in one row; state-dependent actions need grouping and prioritization.
- **Popup visual language is basic**: functional but not refined; destructive confirmations need stronger risk communication.
- **Simple mode and pro mode feel disconnected**: should share the same design language with different density.
- **Empty/loading/error/success states need systemization**: current text-summary line is insufficient for trust and feedback.
- **Settings IA is likely heavy**: settings need progressive disclosure and clearer grouping.
- **Accessibility gaps to audit**: focus visibility, contrast in both themes, hit targets, keyboard flow, screen-reader labels.

## 3. Information Architecture

### Primary navigation (left rail)
- **Tools** group: Duplicates, Similar Images, Similar Videos, Music Duplicates, Big Files, Empty Files, Empty Folders, Temporary Files, Broken Files, Bad Extensions, Bad Names, Invalid Symlinks, Exif Remover, Video Optimizer, Disk Usage.
- **Workspace** group: Directories, Scan Presets (future/optional), Results/History (optional).
- **System** group: Settings, About, Help.

### Persistent layout
| Region | Purpose | Behavior |
|---|---|---|
| Left rail | Tool selection, app identity, settings/help | Collapsible; icon+label expanded, icon-only collapsed |
| Top command bar | Active tool context, scan/stop, primary actions, search/filter | Sticky; contextual by active tool |
| Main content | Results table/gallery/chart | Virtualized; supports selection, sort, preview |
| Right inspector | Preview, metadata, actions for selected item/group | Toggleable; resizable |
| Bottom status drawer | Included/excluded paths, logs/errors, scan summary | Collapsible; tabs for Paths / Activity / Errors |

### Core user flows
1. **Select tool** -> configure scope/paths -> Scan -> review results -> select items -> confirm action -> see outcome.
2. **Disk Usage** -> scan/index -> explore tree/visualization -> open/copy/trash path.
3. **Similar Images** -> scan -> inspect group -> compare -> keep/delete/select.
4. **Simple mode** -> pick common task -> guided scan -> safe cleanup.

## 4. Design Tokens

### 4.1 Color - Dark theme (default)
| Token | Value | Usage |
|---|---:|---|
| `color.bg.canvas` | `#0F1115` | App background |
| `color.bg.surface` | `#161A20` | Main panels |
| `color.bg.surfaceRaised` | `#1C222B` | Cards, popups, inspector |
| `color.bg.surfaceMuted` | `#12161C` | Table header, secondary areas |
| `color.border.subtle` | `#FFFFFF14` | Dividers, containers |
| `color.border.strong` | `#FFFFFF24` | Focus/active borders |
| `color.text.primary` | `#F3F6FA` | Primary text |
| `color.text.secondary` | `#B7C0CC` | Secondary text |
| `color.text.muted` | `#8793A2` | Hints, metadata |
| `color.accent.primary` | `#4C8DFF` | Primary actions, selected nav |
| `color.accent.primaryHover` | `#6AA0FF` | Hover |
| `color.accent.soft` | `#4C8DFF1F` | Selected backgrounds |
| `color.success` | `#3CCB7F` | Success, safe |
| `color.warning` | `#F5B454` | Warnings, caution |
| `color.danger` | `#FF6B6B` | Destructive, errors |
| `color.info` | `#7CC4FF` | Informational |
| `color.focus` | `#8AB4FF` | Focus ring |

### 4.2 Color - Light theme
| Token | Value | Usage |
|---|---:|---|
| `color.bg.canvas` | `#F5F7FA` | App background |
| `color.bg.surface` | `#FFFFFF` | Main panels |
| `color.bg.surfaceRaised` | `#FFFFFF` | Cards/popups with shadow |
| `color.bg.surfaceMuted` | `#EEF3F8` | Table header/secondary |
| `color.border.subtle` | `#0F17240F` | Dividers |
| `color.border.strong` | `#0F172426` | Active borders |
| `color.text.primary` | `#182230` | Primary text |
| `color.text.secondary` | `#4C5B6C` | Secondary text |
| `color.text.muted` | `#68788B` | Hints |
| `color.accent.primary` | `#2F6FED` | Primary actions |
| `color.accent.soft` | `#2F6FED14` | Selected backgrounds |
| `color.danger` | `#E5484D` | Destructive |

### 4.3 Typography
- **UI font**: platform-native sans first (`Segoe UI` Windows, `SF Pro Text` macOS, `Noto Sans`/system Linux); fallback Inter if bundled.
- **Mono/data font**: `JetBrains Mono`/`Cascadia Mono`/system monospace for paths, hashes, sizes where alignment matters.
- **Scale**:
  - `type.display`: 28/34, 600 - rare, onboarding/simple hero only
  - `type.h1`: 22/28, 600 - page title
  - `type.h2`: 18/24, 600 - section title
  - `type.h3`: 15/20, 600 - card/popup title
  - `type.body`: 13/18, 400 - default
  - `type.bodyStrong`: 13/18, 500
  - `type.caption`: 12/16, 400
  - `type.micro`: 11/14, 500 - badges/meta

### 4.4 Spacing, radius, elevation
- **Spacing scale (px)**: 4, 8, 12, 16, 24, 32, 40.
- **Radius**: `r4` small controls, `r8` inputs/buttons, `r12` cards/panels, `r16` modals/large containers.
- **Elevation**:
  - `e0`: no shadow, border only.
  - `e1`: subtle panel separation.
  - `e2`: popovers/dropdowns.
  - `e3`: modal dialogs.
- **Borders**: 1px default; 2px focus ring outside or inside depending on component.

### 4.5 Motion
- Fast: 120ms (hover/color), Standard: 180ms (panel/state), Emphasis: 240ms (modal/overlay).
- Easing: standard cubic-bezier; no bouncy motion for destructive/file operations.
- Respect reduced motion: disable non-essential transitions.

## 5. Component Specifications

### Buttons
| Variant | Use | Style |
|---|---|---|
| Primary | Scan, Confirm safe action | Accent fill, white text, strong focus |
| Secondary | Select, Sort, Save, Preview | Surface raised + border |
| Tertiary | Low-priority contextual actions | Text/icon only |
| Danger | Delete permanently | Danger fill/outline, requires confirmation |
| Warning-safe | Move to trash | Warning/neutral-danger treatment, still confirmed |

States: default, hover, pressed, focused, disabled, loading, destructive-confirm. Minimum hit target 32px desktop, 40px touch.

### Inputs
- Text fields, combo boxes, checkboxes, switches, sliders: consistent height, label placement, helper/error text.
- Validation: inline, specific, actionable; never only color.

### Tables / result lists
- Virtualized `ListView`/selectable table only.
- Sticky header, sortable columns, resizable columns.
- Row states: default, hover, selected, focused, group header, disabled/processing.
- Group headers visually distinct but not heavy; show count/size summary.
- Selection summary always visible.

### Popups / dialogs
- Clear title, concise body, primary/secondary actions aligned consistently.
- Destructive dialogs include: affected count, size, path scope, irreversibility/trash note.
- Support Esc/Enter where safe; never make Enter trigger destructive default.

### Status & feedback
- Scan progress: stage, current/total, percent, ETA optional, cancel.
- Empty state: explain why empty and next action.
- Error state: human-readable cause, file/path context, suggested fix.
- Success toast/status: what changed, count, undo if possible.

## 6. Key Screen Redesigns

### 6.1 Main Workspace (core screen)
- **Top bar**: tool name + short description; right side has Scan/Stop primary CTA, selection count, view options.
- **Left rail**: grouped tools, collapsible, active indicator bar, icons with consistent stroke.
- **Content**: results table as primary surface; optional preview inspector on right.
- **Bottom drawer**: Paths / Activity / Errors tabs; replaces always-visible low-priority text line.
- **Action model**: group actions by intent - Selection, Organize, Remove, Tool-specific.

### 6.2 Scan Progress
- Replace plain progress strip with structured progress card: current stage, item counts, throughput, elapsed, cancel/pause where supported.
- Show non-blocking warnings; final summary includes found groups/items/size.

### 6.3 Similar Images Compare
- Keep side-by-side compare, but refine layout: image canvas dominant, metadata panel secondary, diff controls grouped.
- Keyboard shortcuts visible; selected-for-removal state obvious.

### 6.4 Disk Usage
- Chart/tree split with clear legend and path breadcrumb.
- Selection details in inspector; actions contextual and safe.

### 6.5 Settings
- Split into categories: General, Scanning, Results, Performance, Appearance, Advanced.
- Use progressive disclosure; avoid one long form.
- Preset management visible and understandable.

### 6.6 Simple Mode
- Guided card-based flow: "Find duplicates", "Free disk space", "Clean temporary files".
- Same visual system, larger type and fewer controls.

## 7. Accessibility & Quality Checklist

- [ ] Text contrast meets WCAG AA for normal text.
- [ ] Focus ring visible in dark and light themes.
- [ ] Hit targets >= 32px desktop / 40px touch contexts.
- [ ] Keyboard navigation covers tool rail, table, actions, popups.
- [ ] No color-only status; icons/text labels accompany states.
- [ ] Destructive actions require explicit confirmation.
- [ ] Long paths truncate with tooltip/copy path.
- [ ] Virtualized lists for large result sets.
- [ ] Reduced-motion mode disables nonessential animation.
- [ ] Localization/string length expansion tested.

## 8. Implementation Mapping (Krokiet / Slint)

| Design area | Current files | Planned change |
|---|---|---|
| Design tokens | `krokiet/ui/globals/color_palette.slint`, `fonts.slint`, `text_size.slint` | Expand into semantic token globals; add spacing/radius/elevation/motion constants |
| App shell | `krokiet/ui/main_window.slint` | New layout grid: command bar, content, inspector, status drawer; remove hardcoded branding |
| Left nav | `krokiet/ui/screens/left_side_panel.slint` | Grouped/collapsible rail, better active state, settings/help placement |
| Actions | `krokiet/ui/screens/action_buttons.slint` | Action grouping, primary CTA prominence, contextual overflow menu |
| Results | `krokiet/ui/screens/main_lists.slint`, `components/selectable_tree_view.slint` | Improved table styling, row states, empty states, selection summary |
| Bottom panel | `krokiet/ui/screens/bottom_panel.slint` | Drawer tabs for Paths/Activity/Errors |
| Popups | `krokiet/ui/components/popup_base.slint`, `ui/popups/*` | Unified dialog system, danger variant, clearer footer/actions |
| Settings | `krokiet/ui/screens/settings_list.slint` | Information architecture and progressive disclosure |
| Simple mode | `krokiet/ui/screens/simple_mode.slint` | Guided task cards aligned with same design system |

## 9. Stitch Workflow Plan (when available)

1. **enhance-prompt**: turn this document into screen-specific Stitch prompts.
2. **taste-design**: lock visual direction, anti-patterns, and quality bar.
3. **design-md**: regenerate canonical DESIGN.md from Stitch project decisions.
4. **stitch::generate-design**: generate core screens first (Main Workspace, Scan Progress, Compare, Settings, Simple Mode).
5. **stitch::manage-design-system**: consolidate tokens/components across screens.
6. **stitch::react-components**: only if a React/web front-end is requested; for Krokiet, map to Slint components instead.

## 10. Open Decisions

- Confirm whether redesign scope is Krokiet only, or Krokiet + Cedinia.
- Confirm brand direction: keep Krokiet/Czkawka dual branding or unify.
- Confirm whether "Simple mode" remains first-class or becomes onboarding.
- Confirm target platforms and minimum window sizes for dense data tables.
- Confirm whether dark theme remains default.

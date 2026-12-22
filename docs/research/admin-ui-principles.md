# Admin UI Principles

Handoff document for designing and building admin portals / back-office interfaces.

These principles apply to internal tools in the spirit of WordPress `/wp-admin/`, Django admin, Stripe-style dashboards, and enterprise SaaS admin panels. The primary goal is speed and task completion for people who use the interface all day.

## Core Philosophy

- **Mission control, not a dashboard.** Admins come to *do* work (approve, reconcile, edit, resolve, audit), not just observe metrics.
- **Outcomes over objects.** Organize around workflows and verbs where practical (“Approve KYC”, “Resolve exceptions”) rather than pure data-object lists.
- **Optimize for power users.** Density is a feature when it supports repeated work. Reduce clicks, support keyboard flows, and minimize cognitive load for frequent tasks.
- **Role-based from day one.** Design with RBAC in mind. Show only what a role can act on. Prefer capability checks over hard-coded role names.
- **Delta-first home.** The landing view should answer: What changed? What’s blocked or failing? What needs immediate attention?

## Information Architecture & Navigation

- Map navigation by user goals and tasks before designing individual screens. Do not simply mirror the database schema.
- Prefer a **persistent collapsible left sidebar** as the primary navigation pattern. Allow collapse to icons for dense table work. Keep top-level items roughly in the 5–7 range.
- Group related work (Content, Users, Orders, Settings, etc.). Use consistent labeling (nouns preferred for sections).
- Support a **global command palette** (Cmd/Ctrl+K) for fuzzy search of records, navigation, and actions.
- Use breadcrumbs for hierarchical context.
- Apply **progressive disclosure** (Nielsen Norman Group principle): surface core options first; reveal advanced settings, extra filters, or secondary fields on demand. Avoid deep nesting beyond two levels.
- Keep critical actions in consistent locations across the interface.

## List / Table Views

List views are the primary work surface in most admin interfaces (WordPress list tables, Django change lists, etc.).

Strong list views should include:

- Fast search that matches real lookup patterns (email, ID, name, SKU, order number).
- Quick filters (status, date range, owner, etc.) plus support for stacked / advanced filters.
- Ability to save filter + column + sort combinations as named views.
- Sorting and server-side pagination (preferred over infinite scroll for predictability and bulk operations).
- Column visibility controls and sticky headers / key columns.
- Status indicators (color + icon or text — never color alone).
- Row-level / inline actions for common operations.
- Bulk actions with clear selection count, confirmation or undo, and audit logging.
- Clear empty and no-results states that guide the next action.
- High-density tables with good spacing tokens and scannability.

## Detail / Change Views

- Show the primary record, related records, and a timeline or audit history.
- Make primary actions prominent and visually distinct from destructive ones.
- Require confirmation with impact summary for irreversible or high-impact actions.
- Use fieldsets, tabs, or collapsible sections for rarely needed fields.
- Prefer contextual slide-out drawers for quick edits from a list so users stay in flow.
- Support soft deletes with restore where appropriate.

## Visual & Interaction Principles

- **Clear hierarchy.** One primary verdict or status per screen (largest type, typically top-left). Use type size, weight, and whitespace more than boxes.
- **Color as a signal channel.** Reserve color primarily for state (success, warning, danger, status). Keep brand colors in chrome. Pair color with icons or labels for accessibility.
- **Density without overload.** Support compact vs. comfortable density modes. Use progressive disclosure for depth.
- **Feedback.** Provide clear system status (loading states, success toasts, error states with retry paths, progress for bulk jobs). Prefer optimistic UI where safe.
- **Accessibility.** Target WCAG 2.2 AA. Sufficient contrast (4.5:1 body text, 3:1 UI components). Adequate target sizes. Full keyboard support with visible focus. Never rely on color alone.
- Maintain a consistent design system / design tokens so every screen feels like the same product.

## Security, Accountability & Resilience

- Enforce granular permissions. Hide actions the current user cannot perform.
- Maintain immutable audit logs for important changes.
- Prefer soft deletes with restore.
- Show clear environment indicators (Live vs Staging) and high-visibility banners for impersonation or dangerous modes.
- Design empty states, error states, and loading states intentionally.

## Performance Considerations

- Target snappy interactions on common list filters, searches, and state toggles (ideally sub-200 ms perceived).
- Use server-side pagination, proper indexing, and query optimization (e.g., select_related / prefetch_related equivalents).
- Prefer autocomplete or searchable lookups over giant dropdowns for foreign keys.
- Handle large exports and bulk jobs asynchronously with visible progress.

## WordPress & Django Notes

- **WordPress admin**: Relies on a capability-filtered left menu, Screen Options for personalization, consistent meta boxes, and the list → edit pattern. Keep it lean; hide unused menu items and widgets.
- **Django admin**: Strongly model-centric. Configure `list_display`, `list_filter`, `search_fields`, `ordering`, `fieldsets` (with collapse), actions, and permissions. Excellent for internal CRUD; custom process-centric interfaces are better when workflows diverge from simple model management. Performance (select_related, autocomplete for large FKs, pagination) matters at scale.

## Practical Checklist

- [ ] Map roles, tasks, and navigation structure first
- [ ] Make list views excellent (search, filters, bulk actions, inline actions, saved views)
- [ ] Surface urgent work and deltas on the home screen
- [ ] Implement progressive disclosure, command palette, and contextual drawers
- [ ] Enforce RBAC, audit logging, and clear feedback everywhere
- [ ] Design for density, accessibility, and all-day use
- [ ] Ensure the five-second test: a user can identify the primary status or next action almost immediately
- [ ] Handle empty, loading, error, and no-results states deliberately
- [ ] Prefer soft deletes and recoverable actions where possible

## Summary

The best admin UIs feel fast, predictable, and focused on the actual work people do repeatedly. Prioritize task completion speed, clear hierarchy, progressive disclosure, strong list views, role-based access, and consistent feedback over decorative polish.

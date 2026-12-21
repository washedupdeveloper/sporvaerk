# Design — m23-flow-strip

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | A **reading of the state, not a wizard**: the four steps are derived from `placedCount`, `generated` (`!!stlUrl`) and `canExport` (`hasExports`) and never block editing. | Locking steps behind a Next button (Tracefinity is one canvas, not a wizard; locking would break the flow); clickable steps that switch views (the library strip, canvas, 3D and Export are all on screen already). | `FlowStrip.test.tsx` three states (`data-state`, `aria-current`). |
| D2 | Step rules: **Tools** current while empty then done; **Layout** pending until a tool is placed, current until the STL exists, then done; **3D** pending until the STL exists then done; **Export** current once the STL exists and exports are available. | Separate "generated" flag for 3D (the 3D preview appears exactly when `stlUrl` exists). | `FlowStrip.test.tsx` (empty: Tools current; 2 tools, no STL: Layout current; STL + exports: Export current) and live bin page. |
| D3 | Placement: a thin bar above the library strip (`px-3 py-1.5`, surface background), so it reads first in the right column and stays put. | Inside the canvas (occludes); beside the breadcrumb (cramped in the 200 px sidebar). | Live bin page screenshot / DOM `[data-testid=flow-strip]`. |

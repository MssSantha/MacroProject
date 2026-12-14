# Spreadsheets as tables

File > Open and File > Import read spreadsheets into live tables whose
cells stay editable text, to lay out and print the data (#1564): an Excel
workbook's first sheet (`.xlsx`, read as Print Merge reads it: shared
strings, inline strings and numbers as stored), or a CSV file (comma,
semicolon or tab, whichever the first line has most of; any encoding
the text import reads) or TSV file. Both dialogs list them under
Spreadsheets, and dropping one on the window opens or imports it as the
other formats do. Trailing empty rows are left out; an empty sheet is
an error on the status line.

Each sheet row is a table row and each cell a table cell, in Arial: the
first row bold, cells that read as numbers (digits with signs,
separators, a decimal point, currency or percent) aligned right, the
rest left. Columns start 8 mm wide and grow to their widest text; rows
are 1.5 lines of the text high; hairline black borders, 0.8 mm cell
margins.

## Open

A new drawing named after the file, not tied to it (Save asks where, so
the sheet is never overwritten). A4 pages, 10 mm margins: portrait when
the table fits across, else landscape, and when it is still wider the
text shrinks (whole points, not under 6 pt) so it fits. The rows run
over as many pages as they need, one table per page at the top left
margin, the first row repeated at the top of each.

## Import

The whole sheet as one table, 10 pt, at the top left margin of the
page (or centred in the view, as Options > File Formats sets for every
import), selected, one undo step.

## Checks

`spreadsheet_import::tests`: CSV and TSV rows with their first row,
empty and broken files refused; a bold first row and numbers to the
right; a 150-row sheet over several portrait pages with the first row on
each and every row once; a 30-column sheet on landscape pages with
smaller text; opening a CSV leaves the drawing untied to it, and
importing it adds one selected 3 x 2 table.

## Embed a workbook on the canvas

Object > Insert Object > Embed File lets you pick a worksheet and an
inclusive A1 range such as B3:F20. A blank range follows the used area
on each refresh, including cells far from A1. An explicit range retains
empty edges. The preview is limited to 512 rows, 256 columns and 16,384
cells in total. An automatic preview that exceeds these limits displays
a warning. Choose a smaller explicit range to view another area.
The sheet name and range are stored with the preview in the drawing.

The first cell of a merge supplies its text and
appearance. Merges stop at the preview boundary. The preview reads cell
font names, point sizes, bold, italic, underline, strikeout, text colours
and solid fills. It resolves RGB, indexed and theme colours with tint.

Row heights convert from points to millimetres. Column widths use the
maximum digit width of the Normal font at 96 dpi. Missing fonts may change
spacing. Hidden dimensions, patterned fills, rich text runs and conditional
formatting are not reproduced. Formulas use cached values. Common date, percentage and currency formats use the
stored numeric values. Serial dates respect the workbook's 1900 or 1904
epoch. Month names are English and numeric separators are invariant.
Unsupported preview formats show stored numbers. Select another sheet or
range if automatic detection finds no cells. Unreadable attachments
without a worksheet list retain the file name box.

The complete workbook stays attached to the group in the drawing.
On desktop, double-click the group to open the workbook. Saving in the
external editor updates the table preview and attachment together.
Use Recover Editable Table to select a different sheet or range.

## Linked workbooks and paste

On desktop, copy one XLSX file and press Ctrl+V or use Embed File.
Choose a sheet and range, then optionally enable the source link. The
drawing stores a snapshot and a random key. The path stays in local
settings. A copy of the drawing on the same profile shares the link.
The editor checks modification times once a second. A missing source
leaves the snapshot in place. Opening a linked object opens its source.
Unlink workbook keeps the current snapshot. Undo restores the link.

Paste cells as an XLSX object is off by default. Enable it beside Embed
File to wrap pasted table values and merges in a new workbook. Clipboard
cells do not carry the source workbook, formulas or all formatting.

## Chart and picture previews

A picture or chart appears above the grid when its starting cell is in
the selected range. Offsets and extents use 36,000 EMU per millimetre.
The reader accepts embedded PNG and JPEG files. It prefers a supplied
raster fallback in the same anchor to preserve the original appearance.
External image links are ignored.

The preview uses cached series values. It draws chart and axis titles,
category labels, legend entries, and requested point values, names and
percentages. Font substitution uses the normal text engine. Explicit
colours, theme accents, solid fills, linear gradients on rectangular
regions, marker shapes, line colours and widths are supported in part.

The renderer covers columns and bars, lines, areas, pies, rings, radar,
scatter, bubble, stock and common combinations on one scale. It also
provides simplified previews for waterfall, funnel, treemap, sunburst,
box plots, histograms and Pareto charts with cached extended chart data.
Stacked bars and areas accumulate positive and negative values separately.
Percent stacking divides by the total absolute value of the same sign.
Box plots sample the sorted values at quarter intervals. Histograms use
the stored bin width or count, defaulting to the square root of the sample
count rounded up, with at most 64 bins.

The output is a static 640 by 360 raster. Volume previews project shaded faces using the stored rotation, depth and
perspective where available. Surface charts use a colour grid or a mesh.
Split pies use one pie. Region maps match cached country names or ISO codes
to 177 Natural Earth features offline. Regional and city maps need a
supplied picture. Map projections and national boundaries can differ
from the source. Secondary scales, some
chart styles, exact label placement, effects and formula recalculation
are not reproduced. A missing cache can leave a chart without a preview.
The attached workbook is retained. Limits per worksheet are 48 anchors,
24 MiB of asset data and 16 million decoded pixels. Each chart uses up
to 12 series, 512 points per series and 160 text labels.

### Worksheet cell appearance

The embedded preview uses the first sheet view's grid visibility. A solid
fill suppresses grid lines. Explicit borders remain visible with the grid
off. Border widths use 0.5, 1, 2 or 3 pixels at 96 dpi. Double lines use a
single thick stroke. Diagonal borders are omitted. Each merged side uses
one stroke, preferring the anchor and then the first styled perimeter edge.

General alignment puts numbers on the right and text on the left. The
vertical default is bottom. Cell styles can override both directions.
Center across selection is approximated by centering within the cell.

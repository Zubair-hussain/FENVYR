# tkinter.ttk --- Tk themed widgets: Treeview

The `ttk.Treeview` widget displays a hierarchical collection
of items.
Each item has a textual label, an optional image, and an optional list of data
values.
The data values are displayed in successive columns after the tree label.

The order in which data values are displayed may be controlled by setting
the widget option `displaycolumns`. The tree widget can also display column
headings. Columns may be accessed by number or symbolic names listed in the
widget option columns. See Column Identifiers.

Each item is identified by a unique name. The widget will generate item IDs
if they are not supplied by the caller. There is a distinguished root item,
named `{}`. The root item itself is not displayed; its children appear at the
top level of the hierarchy.

Each item also has a list of tags, which can be used to associate event bindings
with individual items and control the appearance of the item.

The Treeview widget supports horizontal and vertical scrolling, according to
the options described in Scrollable Widget Options and the methods
`Treeview.xview` and `Treeview.yview`.

### Options

This widget accepts the following specific options:

+----------------+--------------------------------------------------------+
| Option         | Description                                            |
+================+========================================================+
| columns        | A list of column identifiers, specifying the number of |
|                | columns and their names.                               |
+----------------+--------------------------------------------------------+
| displaycolumns | A list of column identifiers (either symbolic or       |
|                | integer indices) specifying which data columns are     |
|                | displayed and the order in which they appear, or the   |
|                | string "#all".                                         |
+----------------+--------------------------------------------------------+
| height         | Specifies the number of rows which should be visible.  |
|                | Note: the requested width is determined from the sum   |
|                | of the column widths.                                  |
+----------------+--------------------------------------------------------+
| padding        | Specifies the internal padding for the widget. The     |
|                | padding is a list of up to four length specifications. |
+----------------+--------------------------------------------------------+
| selectmode     | Controls how the built-in class bindings manage the    |
|                | selection. One of "extended", "browse" or "none".      |
|                | If set to "extended" (the default), multiple items may |
|                | be selected. If "browse", only a single item will be   |
|                | selected at a time. If "none", the selection will not  |
|                | be changed.                                            |
|                |                                                        |
|                | Note that the application code and tag bindings can set|
|                | the selection however they wish, regardless of the     |
|                | value  of this option.                                 |
+----------------+--------------------------------------------------------+
| show           | A list containing zero or more of the following values,|
|                | specifying which elements of the tree to display.      |
|                |                                                        |
|                | * tree: display tree labels in column #0.              |
|                | * headings: display the heading row.                   |
|                |                                                        |
|                | The default is "tree headings", that is, show all      |
|                | elements.                                              |
|                |                                                        |
|                | **Note**: Column #0 always refers to the tree column,  |
|                | even if show="tree" is not specified.                  |
+----------------+--------------------------------------------------------+

**Note:**

   Tk 9.0 added several `Treeview` features.
   The *selectmode* option gained the values `"single"` and `"multiple"`;
   the new widget options *selecttype* (`"item"` or `"cell"` selection),
   *striped* (zebra-striped rows), and *titlecolumns* / *titleitems* (columns
   or rows frozen against scrolling) were introduced; the column *separator*
   option was added; and items gained a *hidden* option.
   Tk 9.1 added the *rowheight* and *headingheight* options.

### Item options

The following item options may be specified for items in the insert and item
widget commands.

+--------+---------------------------------------------------------------+
| Option | Description                                                   |
+========+===============================================================+
| text   | The textual label to display for the item.                    |
+--------+---------------------------------------------------------------+
| image  | A Tk Image, displayed to the left of the label.               |
+--------+---------------------------------------------------------------+
| values | The list of values associated with the item.                  |
|        |                                                               |
|        | Each item should have the same number of values as the widget |
|        | option columns. If there are fewer values than columns, the   |
|        | remaining values are assumed empty. If there are more values  |
|        | than columns, the extra values are ignored.                   |
+--------+---------------------------------------------------------------+
| open   | `True`/`False` value indicating whether the item's        |
|        | children should be displayed or hidden.                       |
+--------+---------------------------------------------------------------+
| tags   | A list of tags associated with this item.                     |
+--------+---------------------------------------------------------------+

### Tag options

The following options may be specified on tags:

+------------+-----------------------------------------------------------+
| Option     | Description                                               |
+============+===========================================================+
| foreground | Specifies the text foreground color.                      |
+------------+-----------------------------------------------------------+
| background | Specifies the cell or item background color.              |
+------------+-----------------------------------------------------------+
| font       | Specifies the font to use when drawing text.              |
+------------+-----------------------------------------------------------+
| image      | Specifies the item image, in case the item's image option |
|            | is empty.                                                 |
+------------+-----------------------------------------------------------+

### Column identifiers

Column identifiers take any of the following forms:

* A symbolic name from the list of columns option.
* An integer n, specifying the nth data column.
* A string of the form #n, where n is an integer, specifying the nth display
  column.

Notes:

* Item's option values may be displayed in a different order than the order
  in which they are stored.
* Column #0 always refers to the tree column, even if show="tree" is not
  specified.

A data column number is an index into an item's option values list; a display
column number is the column number in the tree where the values are displayed.
Tree labels are displayed in column #0. If option displaycolumns is not set,
then data column n is displayed in column #n+1. Again, **column #0 always
refers to the tree column**.

### Virtual events

The Treeview widget generates the following virtual events.

+--------------------+--------------------------------------------------+
| Event              | Description                                      |
+====================+==================================================+
| <<TreeviewSelect>> | Generated whenever the selection changes.        |
+--------------------+--------------------------------------------------+
| <<TreeviewOpen>>   | Generated just before settings the focus item to |
|                    | open=True.                                       |
+--------------------+--------------------------------------------------+
| <<TreeviewClose>>  | Generated just after setting the focus item to   |
|                    | open=False.                                      |
+--------------------+--------------------------------------------------+

The `Treeview.focus` and `Treeview.selection` methods can be used
to determine the affected item or items.

### ttk.Treeview

**`Treeview`**

   **`bbox(item, column=None)`**

      Returns the bounding box (relative to the treeview widget's window) of
      the specified *item* in the form (x, y, width, height).

      If *column* is specified, returns the bounding box of that cell. If the
      *item* is not visible (that is, if it is a descendant of a closed item
      or is scrolled offscreen), returns an empty string.

      This shadows the inherited `Misc.bbox`;
      use `tkinter.Misc.grid_bbox` for the grid bounding box.

   **`get_children(item=None)`**

      Returns a tuple of children belonging to *item*.

      If *item* is not specified, returns root children.

   **`set_children(item, *newchildren)`**

      Replaces *item*'s children with *newchildren*.

      Children present in *item* that are not present in *newchildren* are
      detached from the tree. No items in *newchildren* may be an ancestor of
      *item*. Note that not specifying *newchildren* results in detaching
      *item*'s children.

   **`column(column, option=None, **kw)`**

      Query or modify the options for the specified *column*.

      If *kw* is not given, returns a dict of the column option values. If
      *option* is specified then the value for that *option* is returned.
      Otherwise, sets the options to the corresponding values.

      The valid options/values are:

      *id*
         Returns the column name. This is a read-only option.
      *anchor*: One of the standard Tk anchor values.
         Specifies how the text in this column should be aligned with respect
         to the cell.
      *minwidth*: width
         The minimum width of the column in pixels. The treeview widget will
         not make the column any smaller than specified by this option when
         the widget is resized or the user drags a column.
      *separator*: `True`/`False`
         Specifies whether a column separator should be drawn to the right of
         the column.
      *stretch*: `True`/`False`
         Specifies whether the column's width should be adjusted when
         the widget is resized.
      *width*: width
         The width of the column in pixels.

      To configure the tree column, call this with column = "#0"

   **`delete(*items)`**

      Delete all specified *items* and all their descendants.

      The root item may not be deleted.

   **`detach(*items)`**

      Unlinks all of the specified *items* from the tree.

      The items and all of their descendants are still present, and may be
      reinserted at another point in the tree, but will not be displayed.

      The root item may not be detached.

   **`exists(item)`**

      Returns `True` if the specified *item* is present in the tree,
      `False` otherwise.

   **`focus(item=None)`**

      If *item* is specified, sets the focus item to *item*. Otherwise, returns
      the current focus item, or '' if there is none.

      This shadows the inherited `Misc.focus`;
      use `tkinter.Misc.focus_set` to focus the widget itself.

   **`heading(column, option=None, **kw)`**

      Query or modify the heading options for the specified *column*.

      If *kw* is not given, returns a dict of the heading option values. If
      *option* is specified then the value for that *option* is returned.
      Otherwise, sets the options to the corresponding values.

      The valid options/values are:

      *text*: text
         The text to display in the column heading.
      *image*: imageName
         Specifies an image to display to the right of the column heading.
      *anchor*: anchor
         Specifies how the heading text should be aligned. One of the standard
         Tk anchor values.
      *command*: callback
         A callback to be invoked when the heading label is pressed.

      To configure the tree column heading, call this with column = "#0".

   **`identify(component, x, y)`**

      Returns a description of the specified *component* under the point given
      by *x* and *y*, or the empty string if no such *component* is present at
      that position.

   **`identify_row(y)`**

      Returns the item ID of the item at position *y*.

   **`identify_column(x)`**

      Returns the display column identifier of the cell at position *x*.

      The tree column has ID #0.

   **`identify_region(x, y)`**

      Returns one of:

      +-----------+--------------------------------------+
      | region    | meaning                              |
      +===========+======================================+
      | heading   | Tree heading area.                   |
      +-----------+--------------------------------------+
      | separator | Space between two columns headings.  |
      +-----------+--------------------------------------+
      | tree      | The tree area.                       |
      +-----------+--------------------------------------+
      | cell      | A data cell.                         |
      +-----------+--------------------------------------+

      Availability: Tk 8.6.

   **`identify_element(x, y)`**

      Returns the element at position *x*, *y*.

      Availability: Tk 8.6.

   **`index(item)`**

      Returns the integer index of *item* within its parent's list of children.

   **`insert(parent, index, iid=None, **kw)`**

      Creates a new item and returns the item identifier of the newly created
      item.

      *parent* is the item ID of the parent item, or the empty string to create
      a new top-level item. *index* is an integer, or the value "end",
      specifying where in the list of parent's children to insert the new item.
      If *index* is less than or equal to zero, the new node is inserted at
      the beginning; if *index* is greater than or equal to the current number
      of children, it is inserted at the end. If *iid* is specified, it is used
      as the item identifier; *iid* must not already exist in the tree.
      Otherwise, a new unique identifier is generated.

      See Item Options for the list of available options.

   **`item(item, option=None, **kw)`**

      Query or modify the options for the specified *item*.

      If no options are given, a dict with options/values for the item is
      returned.
      If *option* is specified then the value for that option is returned.
      Otherwise, sets the options to the corresponding values as given by *kw*.

   **`reattach(item, parent, index)`**

   **`move(item, parent, index)`**

      Moves *item* to position *index* in *parent*'s list of children.

      It is illegal to move an item under one of its descendants. If *index* is
      less than or equal to zero, *item* is moved to the beginning; if greater
      than or equal to the number of children, it is moved to the end. If *item*
      was detached it is reattached.

      `reattach` is an alias of `move`.

   **`next(item)`**

      Returns the identifier of *item*'s next sibling,
      or '' if *item* is the last child of its parent.
      Equivalent to `after_item(item, hidden=True, recurse=False)`.

   **`parent(item)`**

      Returns the ID of the parent of *item*, or '' if *item* is at the top
      level of the hierarchy.

   **`prev(item)`**

      Returns the identifier of *item*'s previous sibling,
      or '' if *item* is the first child of its parent.
      Equivalent to `before_item(item, hidden=True, recurse=False)`.

   **`after_item(item, *, hidden=False, recurse=True)`**

      Returns the identifier of the item after *item*
      (the first child, a next sibling, or a next sibling of an ancestor),
      or '' if there is none.
      By default only visible items are considered;
      if *hidden* is true, hidden items are included too.
      If *recurse* is false, only siblings of *item* are considered
      (see `next`).

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`before_item(item, *, hidden=False, recurse=True)`**

      Returns the identifier of the item before *item*
      (a previous sibling or the parent of *item*),
      or '' if there is none.
      By default only visible items are considered;
      if *hidden* is true, hidden items are included too.
      If *recurse* is false, only siblings of *item* are considered
      (see `prev`).

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`depth(item)`**

      Returns the number of levels between *item* and the root item.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`haschildren(item)`**

      Returns `True` if *item* has children, `False` otherwise.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`visible(item)`**

      Returns `True` if *item* is visible, `False` otherwise.
      An item is visible if it is not detached, not hidden,
      and all of its ancestors are open and not hidden.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`size(item, *, hidden=False, recurse=False)`**

      Returns the number of children of *item*.
      If *hidden* is true, hidden items are included.
      If *recurse* is true, all descendants of *item* are included.
      Use `''` for the root item.
      `size(item, hidden=True)` equals `len(get_children(item))`
      (which always includes hidden items).

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`range(first, last, *, hidden=False, recurse=True)`**

      Returns a tuple of items from *first* through *last*, inclusive.
      If *hidden* is true, hidden items are included.
      If *recurse* is false, descendants and ancestors are excluded.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`identifier(item, index)`**

      Returns the identifier of the item at *index*
      within *item*'s list of children.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`current()`**

      Returns the current item id and column id as a 2-tuple,
      or an empty tuple if there is none.
      The current item is the item under the mouse pointer.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`expand(*items, recurse=False)`**

      Set all of the specified items to the open state.
      If *recurse* is true, also open all of their descendants;
      this requires Tk 9.1.
      Use `''` for the root item.
      `expand(item)` is equivalent to `item(item, open=True)`.

      New in version 3.16

   **`collapse(*items, recurse=False)`**

      Set all of the specified items to the closed state.
      If *recurse* is true, also close all of their descendants;
      this requires Tk 9.1.
      Use `''` for the root item.
      `collapse(item)` is equivalent to `item(item, open=False)`.

      New in version 3.16

   **`hide(*items, recurse=False)`**

      Hide all of the specified items and all of their child items.
      If *recurse* is true, also hide all of their descendants.
      Use `''` for the root item.
      `hide(item)` is equivalent to `item(item, hidden=True)`.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`unhide(*items, recurse=False)`**

      Unhide all of the specified items.
      If *recurse* is true, also unhide all of their descendants.
      Use `''` for the root item.
      `unhide(item)` is equivalent to `item(item, hidden=False)`.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`detached(item=None)`**

      Returns information about detached items
      (see `detach`).
      Without arguments, returns a tuple of all detached items,
      but not their descendants (see `detached_all`).
      With *item*, returns whether *item* is detached; since Tk 9.1, also
      returns `True` if an ancestor of *item* is detached.

      Requires Tk 9.0 or newer.

      New in version 3.16

   **`detached_all()`**

      Returns a tuple of all detached items and all of their descendants
      (see `detach`).

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellfocus(cell=None)`**

      Get or set the focus cell.
      Without *cell*, returns the focus cell as an `(item, column)` 2-tuple,
      or an empty tuple if there is none.
      With *cell*, sets the focus cell; use `''` to clear it.
      A cell is specified as an `(item, column)` pair.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`sort(parent, *, column=None, command=None, dictionary=False, integer=False, real=False, nocase=False, decreasing=False, ignoreempty=False, recurse=False)`**

      Sort the children of *parent*.
      By default the children are sorted by the value of the first display
      column, as Unicode strings, in increasing order.
      *column* selects the column to sort on.
      *dictionary*, *integer* and *real* select the comparison type;
      *nocase* makes string comparison case-insensitive.
      *command* is a function of two values
      returning a negative, zero or positive number.
      *decreasing* reverses the order.
      *ignoreempty* skips empty values (with *integer* or *real*).
      *recurse* also sorts all descendants.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`search(parent, pattern, *, columns=None, start=None, stop=None, dictionary=False, integer=False, real=False, nocase=False, glob=False, regexp=False, backwards=False, hidden=False, recurse=False, wraparound=False)`**

      Search *parent*'s children for *pattern*
      and return the identifier of the first matching item,
      or `''` if there is no match.
      By default *pattern* is matched for exact equality
      against the value of each displayed column, as Unicode strings,
      searching forwards through the direct children of *parent*.
      *glob* or *regexp* select glob-style or regular expression matching;
      *dictionary*, *integer* and *real* select the comparison type;
      *nocase* makes it case-insensitive.
      *columns* limits the search to the given columns.
      *start* and *stop* bound the search;
      *backwards* reverses its direction;
      *wraparound* continues from the other end.
      *hidden* also searches hidden and closed items;
      *recurse* searches all descendants.

      See `search_all`, `search_cell` and `search_all_cells`.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`search_all(parent, pattern, **kwargs)`**

      Like `search`,
      but returns a tuple of the identifiers of all matching items.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`search_cell(parent, pattern, **kwargs)`**

      Like `search`,
      but returns the first matching cell as an `(item, column)` 2-tuple,
      or an empty tuple if there is no match.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`search_all_cells(parent, pattern, **kwargs)`**

      Like `search`,
      but returns a tuple of all matching cells,
      each an `(item, column)` 2-tuple.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection()`**

      Returns a tuple of the selected cells, each an `(item, column)`
      2-tuple.
      The cell selection is independent from the item selection
      (see `selection`).

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_set(*cells)`**

      The specified cells become the new cell selection.
      Each cell is an `(item, column)` pair.
      Call without arguments to clear the cell selection.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_add(*cells)`**

      Add the specified cells to the cell selection.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_remove(*cells)`**

      Remove the specified cells from the cell selection.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_set_range(first, last, *, hidden=True, recurse=True)`**

      Set the cell selection to the rectangle of cells from *first* to *last*.
      *first* and *last* are the opposite corner cells,
      each an `(item, column)` pair, and must be in displayed columns.
      All other cells are unselected.
      If *hidden* is false, hidden cells are excluded;
      if *recurse* is false, cells in descendant items are excluded.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_add_range(first, last, *, hidden=True, recurse=True)`**

      Like `cellselection_set_range`,
      but adds the rectangle of cells to the cell selection
      instead of replacing it.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_remove_range(first, last, *, hidden=True, recurse=True)`**

      Like `cellselection_set_range`,
      but removes the rectangle of cells from the cell selection.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_anchor(cell=None)`**

      Get or set the cell selection anchor.
      Without *cell*, returns the anchor as an `(item, column)` 2-tuple,
      or an empty tuple if it is unset.
      With *cell*, sets the anchor; use `''` to unset it.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_includes(*cells)`**

      Returns whether all of the specified cells are selected.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`cellselection_present()`**

      Returns whether any cell is selected.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`tag_cell_add(tagname, *cells)`**

      Add the given tag to each of the specified cells.
      Each cell is an `(item, column)` pair.
      Cell tags are independent from item tags.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`tag_cell_remove(tagname, *cells)`**

      Remove the given tag from each of the specified cells.
      If no cell is specified, the tag is removed from all cells.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`tag_cell_has(tagname, cell=None)`**

      Test for a cell tag, or list the cells that have it.
      If *cell* is specified, returns whether that cell has the given tag.
      Otherwise returns a tuple of all cells (as `(item, column)` 2-tuples)
      that have the tag.

      Requires Tk 9.1 or newer.

      New in version 3.16

   **`see(item)`**

      Ensure that *item* is visible.

      Sets all of *item*'s ancestors open option to `True`, and scrolls the
      widget if necessary so that *item* is within the visible portion of
      the tree.

   **`selection()`**

      Returns a tuple of selected items.

      Changed in version 3.8
         `selection()` no longer takes arguments.  For changing the selection
         state use the following selection methods.

   **`selection_set(*items)`**

      *items* becomes the new selection.

      Changed in version 3.6
         *items* can be passed as separate arguments, not just as a single tuple.

   **`selection_add(*items)`**

      Add *items* to the selection.

      Changed in version 3.6
         *items* can be passed as separate arguments, not just as a single tuple.

   **`selection_remove(*items)`**

      Remove *items* from the selection.

      Changed in version 3.6
         *items* can be passed as separate arguments, not just as a single tuple.

   **`selection_toggle(*items)`**

      Toggle the selection state of each item in *items*.

      Changed in version 3.6
         *items* can be passed as separate arguments, not just as a single tuple.

   **`set(item, column=None, value=None)`**

      With one argument, returns a dictionary of column/value pairs for the
      specified *item*. With two arguments, returns the current value of the
      specified *column*. With three arguments, sets the value of given
      *column* in given *item* to the specified *value*.

   **`tag_bind(tagname, sequence=None, callback=None)`**

      Bind a callback for the given event *sequence* to the tag *tagname*.
      When an event is delivered to an item, the callbacks for each of the
      item's tags option are called.

   **`tag_configure(tagname, option=None, **kw)`**

      Query or modify the options for the specified *tagname*.

      If *kw* is not given, returns a dict of the option settings for
      *tagname*. If *option* is specified, returns the value for that *option*
      for the specified *tagname*. Otherwise, sets the options to the
      corresponding values for the given *tagname*.

   **`tag_has(tagname, item=None)`**

      If *item* is specified, returns `True` if the specified *item* has the
      given *tagname* and `False` otherwise.
      Otherwise, returns a tuple of all items that have the specified tag.

      Availability: Tk 8.6

   **`xview(*args)`**

      Query or modify horizontal position of the treeview.

   **`yview(*args)`**

      Query or modify vertical position of the treeview.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.ttk.html. Licence: PSF License 2, examples 0BSD.

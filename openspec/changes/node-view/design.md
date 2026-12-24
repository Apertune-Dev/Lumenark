# Design: Node View

- A window that opens with "Nodes" in the Layers panel. The stack stays visible, and both show the same data,
  so nothing is stored for the view.
- The photo goes from left to right. A group is a frame around its layers. Masks are below their layers.
- Nodes are placed automatically, because their order has a meaning.
- A mask dropped on another layer is moved there. If that layer has one already, they are exchanged, so that
  nothing gets lost. It is one step for undo. Dropping it elsewhere does nothing.
- A layer dropped on another one is moved like in the stack.
- A click on a mask opens its settings. The context menu of a layer is the same as in the stack.

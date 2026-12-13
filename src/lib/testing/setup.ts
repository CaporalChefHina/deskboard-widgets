// Browser APIs jsdom lacks and bits-ui menus use (pointer capture, scrolling an item in).
const proto = Element.prototype as Element & Record<string, unknown>;
proto.hasPointerCapture ??= () => false;
proto.setPointerCapture ??= () => undefined;
proto.releasePointerCapture ??= () => undefined;
proto.scrollIntoView ??= () => undefined;

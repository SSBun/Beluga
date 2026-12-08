ObjC.import("AppKit");
function run(args) {
  const board = $.NSPasteboard.pasteboardWithName($.NSPasteboardNameDrag);
  const count = Number(board.changeCount);
  if (!args.length) return JSON.stringify({ changeCount: count });
  if (count <= Number(args[0])) return JSON.stringify({ changeCount: count, changed: false });
  const item = board.stringForType($("public.file-url"));
  const text = item.isNil() ? null : ObjC.unwrap(item);
  const url = text ? $.NSURL.URLWithString($(text)) : null;
  const path = url && !url.isNil() ? ObjC.unwrap(url.path) : null;
  const matches = path === args[1];
  return JSON.stringify({ changeCount: count, changed: true, matchesExpected: matches,
    fileURL: matches ? text : "非目标数据，不记录", types: ObjC.deepUnwrap(board.types) });
}

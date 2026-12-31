export const entrypoints = [
  "\n  // The list waits for one request, and each Card then requests its president.\n  fn(ids: Array<PresidentId>) => {\n    presidents(ids) {\n      terms {\n        fetch {\n          Card\n        }\n      }\n    }\n  }\n",
  "fn() => MountRushmorePage",
  "fn(pageSize: Number) => TimelinePage(pageSize)",
  "fn(termId: TermId) => GalleryPage(termId)",
  "fn(termId: TermId) => LineagePage(termId)"
];

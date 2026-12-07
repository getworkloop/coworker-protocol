/* File snapshots and document scanner transport only. rbel scan-unit owns import semantics.
 * Include after Buffer, append(), readfile(), fail(), MAX_FILES and PATH_MAX.
 * scan(unit,context) fills imports and returns 0 on success. */
typedef struct { char *line, *binding_name; int named_code, bare_string; Buffer text; } ModBlock;
typedef struct { char *line, *name; Buffer text; } ModExampleBlock;
typedef struct { char *line, *name; Buffer expression, expected; char separator; size_t block_line; } ModExample;
typedef struct { char *path, *alias, *line; } ModImport;
typedef struct {
  char *id, *path, *label;
  dev_t device; ino_t inode; int active;
  Buffer source;
  ModBlock *blocks; size_t block_count;
  ModExampleBlock *example_blocks; size_t example_block_count;
  ModExample *examples; size_t example_count;
  ModImport *imports; size_t import_count;
} ModUnit;
typedef struct { size_t importer, target; char *authored_path; } ModEdge;
typedef struct {
  ModUnit units[MAX_FILES]; size_t unit_count;
  size_t roots[MAX_FILES], root_count;
  ModEdge edges[MAX_FILES * MAX_FILES]; size_t edge_count;
  size_t source_bytes, example_count;
  char base[PATH_MAX];
} ModGraph;

static char *mod_decimal(size_t value) {
  char buffer[32]; snprintf(buffer, sizeof(buffer), "%zu", value); return strdup(buffer);
}
static int mod_blank(const char *s, size_t n) {
  for (size_t i = 0; i < n; ++i) if (!isspace((unsigned char)s[i])) return 0;
  return 1;
}
static int mod_label_valid(const char *name) {
  if (!name[0] || name[0] < 'a' || name[0] > 'z') return 0;
  for (size_t p = 1; name[p]; ++p)
    if (!((name[p] >= 'a' && name[p] <= 'z') || (name[p] >= '0' && name[p] <= '9') || name[p] == '-')) return 0;
  return 1;
}
static void mod_example_block(ModUnit *unit, const char *name, size_t line,
                              const char *body, size_t size) {
  if (unit->example_block_count >= 2048) fail("%s: too many examples", unit->label);
  ModExampleBlock *next = realloc(unit->example_blocks, (unit->example_block_count + 1) * sizeof(*next));
  if (!next) fail("module loader allocation failed");
  unit->example_blocks = next;
  ModExampleBlock *block = &next[unit->example_block_count++];
  *block = (ModExampleBlock){.line = mod_decimal(line), .name = name ? strdup(name) : NULL};
  append(&block->text, body, size);
}
static void mod_extract(ModUnit *unit, void (*scan_document)(ModUnit *)) {
  size_t length = strlen(unit->path);
  if (length < 3 || strcmp(unit->path + length - 3, ".md")) {
    unit->blocks = calloc(1, sizeof(*unit->blocks));
    if (!unit->blocks) fail("module loader allocation failed");
    unit->block_count = 1;
    unit->blocks[0].line = strdup("1");
    append(&unit->blocks[0].text, unit->source.data, unit->source.size);
  } else {
    scan_document(unit);
  }
}
static char *mod_display_label(const char *base, const char *path) {
  size_t n = strlen(base);
  if (n == 1 && base[0] == '/') return strdup(path + 1);
  if (!strncmp(base, path, n) && path[n] == '/') return strdup(path + n + 1);
  size_t p = 0, common = 0;
  while (base[p] && path[p] && base[p] == path[p]) { if (base[p] == '/') common = p + 1; ++p; }
  Buffer label = {0};
  for (p = common; base[p];) {
    while (base[p] == '/') ++p;
    if (!base[p]) break;
    append(&label, "../", 3); while (base[p] && base[p] != '/') ++p;
  }
  append(&label, path + common, strlen(path + common)); return label.data;
}
static size_t mod_load_unit(ModGraph *graph, const char *path, const char *importer, const char *authored, const char *line,
                           void (*scan_document)(ModUnit *), int (*scan)(ModUnit *, void *), void *context) {
  char resolved[PATH_MAX]; struct stat st;
  if (!realpath(path, resolved) || stat(resolved, &st)) {
    if (importer) fail("%s:%s: import %s: %s", importer, line, authored, strerror(errno));
    fail("%s: %s", path, strerror(errno));
  }
  if (!S_ISREG(st.st_mode)) fail("%s: source must be a regular file", resolved);
  for (size_t i = 0; i < graph->unit_count; ++i) {
    ModUnit *prior = &graph->units[i];
    if (prior->device == st.st_dev && prior->inode == st.st_ino) {
      if (prior->active) fail("%s:%s: import cycle through %s", importer ? importer : resolved, line ? line : "1", authored ? authored : resolved);
      return i;
    }
  }
  if (graph->unit_count == MAX_FILES) fail("too many source files (maximum 32)");
  size_t index = graph->unit_count++; ModUnit *unit = &graph->units[index]; memset(unit, 0, sizeof(*unit));
  unit->device = st.st_dev; unit->inode = st.st_ino; unit->path = strdup(resolved); unit->active = 1;
  char id[32]; snprintf(id, sizeof(id), "unit-%zu", index); unit->id = strdup(id);
  unit->label = mod_display_label(graph->base, resolved);
  unit->source = readfile(resolved); graph->source_bytes += unit->source.size;
  if (graph->source_bytes > 512 * 1024) fail("combined source exceeds 512 KiB");
  mod_extract(unit, scan_document);
  if (scan(unit, context)) fail("%s: rbel scan-unit failed", unit->label);
  graph->example_count += unit->example_count;
  if (graph->example_count > 2048) fail("too many executable examples");
  if (unit->import_count > MAX_FILES) fail("%s: too many imports", unit->label);
  for (size_t i = 0; i < unit->import_count; ++i) {
    ModImport *item = &unit->imports[i];
    if (!item->path || !*item->path || item->path[0] == '/' || item->path[0] == '~' || strchr(item->path, ':'))
      fail("%s:%s: import requires a relative path", unit->label, item->line ? item->line : "0");
    for (const unsigned char *c = (const unsigned char *)item->path; *c; ++c)
      if (*c < 32 || *c == 127) fail("%s:%s: invalid import path", unit->label, item->line);
    char dependency[PATH_MAX]; char *slash = strrchr(resolved, '/');
    if (snprintf(dependency, sizeof(dependency), "%.*s/%s", (int)(slash - resolved), resolved, item->path) >= (int)sizeof(dependency)) fail("import path too long");
    size_t target = mod_load_unit(graph, dependency, unit->label, item->path, item->line, scan_document, scan, context);
    int present = 0;
    for (size_t j = 0; j < graph->edge_count; ++j)
      if (graph->edges[j].importer == index && !strcmp(graph->edges[j].authored_path, item->path)) present = 1;
    if (!present) {
      if (graph->edge_count >= MAX_FILES * MAX_FILES) fail("too many import edges");
      graph->edges[graph->edge_count++] = (ModEdge){index, target, strdup(item->path)};
    }
  }
  unit->active = 0; return index;
}
static void mod_load_graph(ModGraph *graph, const char **paths, size_t count, void (*scan_document)(ModUnit *), int (*scan)(ModUnit *, void *), void *context) {
  if (!count || count > MAX_FILES) fail("invalid number of source roots");
  memset(graph, 0, sizeof(*graph));
  char root[PATH_MAX]; if (!realpath(paths[0], root)) fail("%s: %s", paths[0], strerror(errno));
  char *slash = strrchr(root, '/'); if (!slash) fail("invalid source root");
  size_t length = (size_t)(slash - root); if (!length) length = 1;
  memcpy(graph->base, root, length); graph->base[length] = 0;
  for (size_t i = 0; i < count; ++i) graph->roots[graph->root_count++] = mod_load_unit(graph, paths[i], NULL, NULL, NULL, scan_document, scan, context);
}
static void mod_free_graph(ModGraph *graph) {
  for (size_t i = 0; i < graph->unit_count; ++i) {
    ModUnit *unit = &graph->units[i]; free(unit->id); free(unit->path); free(unit->label); free(unit->source.data);
    for (size_t j = 0; j < unit->block_count; ++j) { free(unit->blocks[j].line); free(unit->blocks[j].text.data); }
    for (size_t j = 0; j < unit->example_count; ++j) { ModExample *e = &unit->examples[j]; free(e->line); free(e->name); free(e->expression.data); free(e->expected.data); }
    for (size_t j = 0; j < unit->import_count; ++j) { free(unit->imports[j].path); free(unit->imports[j].alias); free(unit->imports[j].line); }
    for (size_t j = 0; j < unit->example_block_count; ++j) {
      ModExampleBlock *block = &unit->example_blocks[j];
      free(block->line); free(block->name); free(block->text.data);
    }
    free(unit->blocks); free(unit->example_blocks); free(unit->examples); free(unit->imports);
  }
  for (size_t i = 0; i < graph->edge_count; ++i) free(graph->edges[i].authored_path);
  memset(graph, 0, sizeof(*graph));
}

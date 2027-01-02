# Tasks

- [x] 1. Store the version of the edit format in the catalog, and compare it before opening
- [x] 2. Tests: older and missing versions, no backup at the second start, newer versions, copies and restored backups,
  read-only catalogs, damaged catalogs with an older edit format, and the MCP server
- [x] 3. Try the update in the running app, with a library from the version before
- [x] 4. Spec, architecture, feature map, MCP guide, and roadmap

Tried with a library that the version before this change created, with three photos: the first start showed "The library was updated
for this version", and the backup "Before an update" has the old number. The second start created none.
The number 1 in the test of the MCP server stands for any older format.

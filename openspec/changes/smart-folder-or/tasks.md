# Tasks: Smart Folder OR Conditions

- [x] Add `match_any: bool` to `PhotoFilter` in lumenark-core
- [x] Modify `Condition::matches()` to handle OR mode
- [x] Update `is_active()` to ignore `match_any` when alone
- [x] Add UI toggle (All / Any) in filter bar
- [x] Tests: OR mode with various condition combinations
- [x] Tests: empty filter in OR mode matches everything
- [x] Tests: backward compatibility (default is AND)
- [x] Tests: `match_any` alone doesn't make filter active
- [x] Update roadmap (AND/OR gap resolved, one-place gap remains)

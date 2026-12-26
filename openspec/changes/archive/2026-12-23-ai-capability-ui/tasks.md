# Tasks: Wire AI Capabilities to UI

- [x] Add TaskResult::AiTagged variant to tasks.rs
- [x] Add PhotoAction::AutoTag variant to library_view.rs
- [x] Add "Auto-Tag" button in library_details.rs
- [x] Add run_async() method to Tasks for async AI operations
- [x] Implement start_auto_tag() in ai_tasks.rs
- [x] Implement ai_provider_for() helper for provider lookup
- [x] Handle AiTagged result: create/assign keywords via finish_auto_tag()
- [x] Add cloud warning check before remote operations
- [x] Handle "no provider assigned" error gracefully
- [x] Add tokio-util dependency to lumenark-app

## Deferred (follow-up PRs)

- [ ] AI Denoise button in Detail tab
- [ ] Culling Assist in Library loupe view
- [ ] Natural Language Edit in Develop
- [ ] Batch progress dialog for multi-photo operations

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).

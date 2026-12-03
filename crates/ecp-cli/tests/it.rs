//! One test binary for this crate's integration tests: one link
//! instead of one per file. A new `tests/<name>.rs` needs `mod <name>;` here.

#![allow(
    clippy::incompatible_msrv,
    reason = "tests are not shipped and build on the CI's stable toolchain; std::fs::set_times needs 1.99"
)]

#[path = "common/baseline.rs"]
mod baseline;
mod common;
#[path = "common/parity.rs"]
mod parity;
#[path = "common/strict_parity.rs"]
mod strict_parity;

mod admin_group_cmd;
mod admin_index_force_test;
mod admin_mcp_test;
mod admin_sessions_list_test;
mod admin_smoke;
mod admin_status_all_hosts_test;
mod admin_verify_resolver_test;
mod analyze_here_cmd;
mod analyze_routing;
mod auto_ensure;
mod blind_spots_python;
mod broken_pipe_stdout;
mod build_mode;
mod build_semaphore_test;
mod caveat_payload;
mod class_membership_inspect;
mod cli_help_surface_test;
mod cli_surface;
mod cli_surface_invariants;
mod commit_lookup;
mod compute_hits_tantivy;
mod concurrency_hook_flock;
mod config_cmd;
mod config_php_swift;
mod constructor_bare_name;
mod context_cmd;
mod context_cypher_edge_metadata;
mod contracts_cmd;
mod contracts_record;
mod ctor_readers;
mod custom_graph_no_fallback;
mod custom_graph_overlay_scope;
mod cypher_aggregation;
mod cypher_content;
mod cypher_error_messages;
mod cypher_exists_predicate;
mod cypher_multi_hop;
mod cypher_overlay_view;
mod cypher_toon_format;
mod diff_a_mode_test;
mod diff_baseline_resolve_test;
mod diff_baseline_reuse;
mod diff_bindings_test;
mod diff_build_payload;
mod diff_contracts_test;
mod diff_no_stash_test;
mod diff_output_test;
mod diff_routes_test;
mod diff_section_all_test;
mod diff_symbols_test;
mod dirname_picker;
mod doctor_coverage_check;
mod doctor_git_hook_check;
mod dump_resolver_wiring_test;
mod engine_header;
mod engine_header_hints;
mod error_labels;
mod exports_go_ruby_c_dart;
mod fanout_php;
mod fanout_python;
mod find_bm25_caveat;
mod find_bm25_fallback;
mod find_bm25_selector_cwd;
mod find_caller_count_calls_only;
mod find_cmd;
mod find_event_mirrors_cmd;
mod find_schema_bindings_cmd;
mod find_schema_bindings_not_found_err;
mod find_substring_fallback;
mod find_tx_patterns_cmd;
mod find_untracked_overlay;
mod find_warm_attach_head;
mod flow_cmd;
mod force_rebuild_concurrent_test;
mod format_flag_value_enum;
mod fragment_route_key;
mod framework_aware_java;
mod framework_aware_python;
mod framework_aware_rust;
mod framework_aware_typescript;
mod framework_gates;
mod gc;
mod gc_fragment_publish;
mod git_cache_fs;
mod git_hostile_repo_config;
mod git_safe_exec_guard;
mod git_state;
mod graph_format_v13_migration;
mod group_at_repo_top_level_errors;
mod group_consumer_role;
mod group_contracts;
mod group_extract_go_grpc;
mod group_extract_go_http;
mod group_extract_java_grpc;
mod group_extract_java_http;
mod group_extract_node_grpc;
mod group_extract_node_http;
mod group_extract_python_grpc;
mod group_extract_python_http;
mod group_extract_rust_grpc;
mod group_extract_rust_http;
mod group_extractor_registry;
mod group_find;
mod group_impact;
mod group_matching;
mod group_stale_caveat;
mod group_status;
mod group_storage;
mod group_summary;
mod group_sync;
mod heuristic_filter_structural;
mod hint;
mod hook_dispatch_test;
mod hook_e2e_smoke_test;
mod hook_handle;
mod hook_install_settings_test;
mod hook_marker_cycle_test;
mod hook_post_tool_use_test;
mod hook_pre_tool_use_test;
mod hook_search_delta_test;
mod hook_session_start_autowatch;
mod hook_session_start_test;
mod hook_single_emit_test;
mod impact_ambiguity_caveat;
mod impact_ambiguous_callers;
mod impact_ambiguous_candidates;
mod impact_baseline_changed_paths;
mod impact_baseline_downstream_fallback;
mod impact_baseline_scoped_pipeline;
mod impact_batch;
mod impact_build_payload;
mod impact_closure;
mod impact_cmd;
mod impact_file_suffix;
mod impact_fixture_unit;
mod impact_fqn;
mod impact_heuristic_callers;
mod impact_heuristic_filter;
mod impact_literal_note;
mod impact_overlay_caveat_matrix;
mod impact_overlay_view;
mod impact_test_callers;
mod impact_test_coverage;
mod impact_unexplained_refs;
mod imports_edge_inspect;
mod incremental_full_parity;
mod incremental_skips_unchanged_symbols;
mod insight_cmd;
mod inspect_cmd;
mod inspect_cpp_namespace_qualified_calls;
mod inspect_csharp_namespace_qualified_calls;
mod inspect_enum_variants_and_decorators;
mod inspect_fqn;
mod inspect_heuristic_section;
mod inspect_module_qualified_calls;
mod inspect_overlay_view;
mod inspect_php_namespace_qualified_calls;
mod inspect_rust_inline_mod_qualified_calls;
mod inspect_symbol_span;
mod inspect_tabular_toon;
mod inspect_target;
mod install_hook_refusal;
mod l1_overlay_integration;
mod ladder_call_entry_parity;
mod ladder_import_member_parity;
mod ladder_lexical_tail_parity;
mod ladder_qualifier_parity;
mod lexical_parent_table;
mod linked_worktree_commands;
mod local_graph_dump;
mod module_discovery_parity;
mod omitted_files_are_reported;
mod overlay_ambiguity_caveat;
mod overlay_c_cpp_header_parity;
mod overlay_config_only_edit;
mod overlay_csharp_access_parity;
mod overlay_csharp_extension_parity;
mod overlay_csharp_partial_parity;
mod overlay_differential_parity;
mod overlay_function_reference_parity;
mod overlay_heritage_parity;
mod overlay_initializer_call_parity;
mod overlay_java_static_import_parity;
mod overlay_nearest_copy_parity;
mod overlay_own_member_parity;
mod overlay_owner_pick_parity;
mod overlay_parsed_language;
mod overlay_path_alias_barrel_parity;
mod overlay_provider_set;
mod overlay_qualified_call_parity;
mod overlay_receiver_scope_parity;
mod overlay_reexport_parity;
mod overlay_removed_module;
mod overlay_resolver_parity;
mod overlay_rust_cross_crate;
mod overlay_self_parity;
mod overlay_ts_namespace_export_parity;
mod overlay_type_annotation_parity;
mod overlay_untyped_member_parity;
mod overlay_variant_ref_parity;
mod overlay_view_fidelity;
mod overlay_view_inputs;
mod overlay_writer;
mod overlay_writer_symbols;
mod owner_display_sites;
mod parse_cache;
mod parse_to_fragment;
mod path_literal_nested_owner;
mod path_query;
mod pattern_cmd;
mod peer_dispatch;
mod peer_inbox_0_9_1_fixture;
mod peer_render;
mod peers_cmd_msg;
mod peers_cmd_status;
mod peers_concern_impact_cache_invalidation;
mod peers_e2e;
mod peers_inbox_drain;
mod peers_plan;
mod peers_scale;
mod peers_soft_concern;
mod peers_symbol_level_filter;
mod peers_two_session_dirty_event;
mod peers_two_session_msg;
mod peers_watch_lifecycle;
mod processes_cmd;
mod promotion;
mod prune_cmd;
mod read_context;
mod reads_field_impact;
mod receiver_types_c;
mod receiver_types_cpp;
mod receiver_types_dart;
mod receiver_types_go;
mod receiver_types_php;
mod receiver_types_python;
mod receiver_types_ruby;
mod receiver_types_rust;
mod receiver_types_swift;
mod refuse_home_index;
mod rename_removed;
mod repo_identity;
mod repo_selector;
mod repo_selector_no_silent_fallback;
mod resolution_fallback_rows;
mod review_e2e;
mod review_verdicts_cross_lang_test;
mod review_verdicts_indirect_dispatch_test;
mod review_verdicts_test;
mod routes_cmd;
mod routing_cold_index;
mod ruby_cross_file_mixin;
mod rust_lexical_scope_cli;
mod score_source_tagging;
mod search_batch;
mod search_buckets;
mod search_cmd;
mod session_state_test;
mod shadow_zero_mtime;
mod shape_check_ab;
mod shape_check_build_payload;
mod shape_check_cmd;
mod shape_check_filter_noshape;
mod shape_check_route_filter;
mod silent_drop_bm25_truncate_and_callees;
mod silent_drop_event_mirrors_threshold;
mod silent_drop_find_take1;
mod silent_drop_find_test_exclude;
mod silent_drop_inspect_impl_filter;
mod silent_drop_routes_fallback;
mod size_cap_paths;
mod stored_commits_prev_release;
mod stored_formats_mixed_cache;
mod stored_formats_prev_release;
mod strict_overlay_configs;
mod strict_overlay_decorates;
mod strict_overlay_framework;
mod strict_overlay_heritage;
mod strict_overlay_imports;
mod strict_overlay_membership;
mod strict_overlay_overrides;
mod strict_overlay_parity;
mod strict_overlay_records;
mod summary_build_payload;
mod summary_cmd;
mod summary_frameworks;
mod supply_chain_pins;
mod synthetic_annotation_no_panic;
mod tantivy_build;
mod tantivy_empty_index;
mod target_resolver;
mod telemetry_test_isolation;
mod tool_map_build_payload;
mod tool_map_cmd;
mod tsconfig_paths;
mod uid_assign_parity;
mod uninstall_cmd;
mod usage_cmd;
mod workspace_scope_resolution;
mod workspace_scopes;

/// Stands for: a test file outside every target never runs, and nothing
/// reports it. Each `tests/*.rs` is a `mod` here or its own `[[test]]`.
#[test]
fn test_it_every_test_file_is_registered_in_one_target() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = include_str!("it.rs");
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    let mut missing: Vec<String> = std::fs::read_dir(dir.join("tests"))
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".rs").map(str::to_owned))
        .filter(|stem| stem != "it")
        .filter(|stem| {
            !root
                .lines()
                .any(|l| l.trim_start_matches("pub ") == format!("mod {stem};"))
                && !manifest
                    .lines()
                    .any(|l| l.trim() == format!("path = \"tests/{stem}.rs\""))
        })
        .collect();
    missing.sort();
    assert!(
        missing.is_empty(),
        "add `mod <name>;` to tests/it.rs for: {missing:?}"
    );
}

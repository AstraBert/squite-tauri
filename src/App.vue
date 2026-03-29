<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

const dbFilePath = ref<string>("");
const query = ref<string>("");
const allowModify = ref<boolean>(false);
const errorMessage = ref<string | null>(null);
const selectQueryResult = ref<[string, any[]][] | null>(null);
const modifyQueryResult = ref<number | null>(null);
const isLoading = ref<boolean>(false);

function clearResults() {
    errorMessage.value = null;
    selectQueryResult.value = null;
    modifyQueryResult.value = null;
}

async function browseForDb() {
    const selected = await open({
        multiple: false,
        filters: [
            {
                name: "SQLite Database",
                extensions: ["db", "sqlite", "sqlite3"],
            },
        ],
    });
    if (selected && typeof selected === "string") {
        dbFilePath.value = selected;
    }
}

async function runQuery() {
    clearResults();
    isLoading.value = true;

    if (allowModify.value) {
        invoke("execute_sqlite_statement", {
            query: query.value,
            dbFile: dbFilePath.value,
        })
            .then((r) => {
                modifyQueryResult.value = r as number;
            })
            .catch((e) => {
                errorMessage.value = e;
            })
            .finally(() => {
                isLoading.value = false;
            });
    } else {
        invoke("execute_sqlite_query", {
            query: query.value,
            dbFile: dbFilePath.value,
        })
            .then((r) => {
                selectQueryResult.value = r as [string, any[]][];
            })
            .catch((e) => {
                errorMessage.value = e;
            })
            .finally(() => {
                isLoading.value = false;
            });
    }
}

function handleKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
        runQuery();
    }
}

// Derive row count from columnar data
function rowCount(result: [string, any[]][]): number {
    return result.length > 0 ? result[0][1].length : 0;
}
</script>

<template>
    <div class="app">
        <!-- <a
                    href="https://github.com"
                    class="github-link"
                    target="_blank"
                >
                    <svg viewBox="0 0 16 16" fill="currentColor">
                        <path
                            d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"
                        />
                    </svg>
                    GitHub
                </a> -->

        <main class="main">
            <header class="topbar">
                <h1 class="page-title">SqUIte</h1>
                <div class="topbar-actions">
                    <label class="toggle-row">
                        <div
                            class="toggle-switch"
                            :class="{ active: allowModify }"
                            @click="allowModify = !allowModify"
                        >
                            <div class="toggle-thumb"></div>
                        </div>
                        <span class="toggle-label">Allow modifications</span>
                    </label>
                </div>
            </header>

            <div class="workspace">
                <!-- DB File Input -->
                <section class="panel">
                    <label class="field-label">
                        <svg viewBox="0 0 16 16" fill="none">
                            <ellipse
                                cx="8"
                                cy="5"
                                rx="6"
                                ry="3"
                                stroke="currentColor"
                                stroke-width="1.5"
                            />
                            <path
                                d="M2 5v6c0 1.66 2.69 3 6 3s6-1.34 6-3V5"
                                stroke="currentColor"
                                stroke-width="1.5"
                            />
                        </svg>
                        Database File
                    </label>
                    <div class="db-path-row">
                        <input
                            class="path-input"
                            v-model="dbFilePath"
                            placeholder="/absolute/path/to/database.db"
                            spellcheck="false"
                        />
                        <button class="browse-btn" @click="browseForDb">
                            <svg viewBox="0 0 16 16" fill="none">
                                <path
                                    d="M1 4.5A1.5 1.5 0 012.5 3h2.88l1.12 1.5H13.5A1.5 1.5 0 0115 6v6a1.5 1.5 0 01-1.5 1.5h-11A1.5 1.5 0 011 12V4.5z"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                            </svg>
                            Browse
                        </button>
                    </div>
                </section>

                <!-- Query Editor -->
                <section class="panel">
                    <label class="field-label">
                        <svg viewBox="0 0 16 16" fill="none">
                            <path
                                d="M3 4l4 4-4 4M9 12h4"
                                stroke="currentColor"
                                stroke-width="1.5"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            />
                        </svg>
                        SQL Query
                        <span class="field-hint">⌘↵ to run</span>
                    </label>
                    <div class="editor-wrapper">
                        <div class="editor-gutter">
                            <template
                                v-for="i in Math.max(
                                    query.split('\n').length,
                                    1,
                                )"
                                :key="i"
                            >
                                <span>{{ i }}</span>
                            </template>
                        </div>
                        <textarea
                            class="sql-editor"
                            v-model="query"
                            placeholder="SELECT * FROM table_name;"
                            spellcheck="false"
                            @keydown="handleKeydown"
                        ></textarea>
                    </div>
                </section>

                <!-- Actions -->
                <div class="actions-row">
                    <button
                        class="run-btn"
                        :class="{ 'run-btn--modify': allowModify }"
                        :disabled="
                            isLoading || !query.trim() || !dbFilePath.trim()
                        "
                        @click="runQuery"
                    >
                        <svg v-if="!isLoading" viewBox="0 0 16 16" fill="none">
                            <path d="M4 3l9 5-9 5V3z" fill="currentColor" />
                        </svg>
                        <svg
                            v-else
                            class="spin"
                            viewBox="0 0 16 16"
                            fill="none"
                        >
                            <circle
                                cx="8"
                                cy="8"
                                r="6"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-dasharray="28"
                                stroke-dashoffset="10"
                            />
                        </svg>
                        {{
                            isLoading
                                ? "Running…"
                                : allowModify
                                  ? "Execute Statement"
                                  : "Run Query"
                        }}
                    </button>
                    <button
                        class="clear-btn"
                        @click="
                            clearResults();
                            query = '';
                        "
                        :disabled="
                            (isLoading ||
                                !query.trim() ||
                                !dbFilePath.trim()) &&
                            !selectQueryResult &&
                            !modifyQueryResult
                        "
                    >
                        <svg viewBox="0 0 16 16" fill="none">
                            <path
                                d="M3 3l10 10M13 3L3 13"
                                stroke="currentColor"
                                stroke-width="1.5"
                                stroke-linecap="round"
                            />
                        </svg>
                        Clear
                    </button>
                </div>

                <!-- Results -->
                <Transition name="fade-up">
                    <section
                        v-if="errorMessage"
                        class="result-panel result-panel--error"
                    >
                        <div class="result-header">
                            <svg viewBox="0 0 16 16" fill="none">
                                <circle
                                    cx="8"
                                    cy="8"
                                    r="6"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                                <path
                                    d="M8 5v3M8 11v.5"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                    stroke-linecap="round"
                                />
                            </svg>
                            Error
                        </div>
                        <pre class="error-text">{{ errorMessage }}</pre>
                    </section>

                    <section
                        v-else-if="modifyQueryResult !== null"
                        class="result-panel result-panel--success"
                    >
                        <div class="result-header">
                            <svg viewBox="0 0 16 16" fill="none">
                                <path
                                    d="M2.5 8.5l4 4 7-8"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                />
                            </svg>
                            Statement executed successfully
                        </div>
                        <p class="success-detail">
                            {{ modifyQueryResult }} row{{
                                modifyQueryResult !== 1 ? "s" : ""
                            }}
                            affected.
                        </p>
                    </section>

                    <section
                        v-else-if="selectQueryResult !== null"
                        class="result-panel result-panel--table"
                    >
                        <div class="result-header">
                            <svg viewBox="0 0 16 16" fill="none">
                                <rect
                                    x="1"
                                    y="1"
                                    width="14"
                                    height="14"
                                    rx="2"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                                <path
                                    d="M1 5h14M5 5v9"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                            </svg>
                            Results
                            <span class="row-badge"
                                >{{ rowCount(selectQueryResult) }} rows</span
                            >
                        </div>
                        <div class="table-scroll">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th
                                            v-for="[
                                                colName,
                                            ] in selectQueryResult"
                                            :key="colName"
                                        >
                                            {{ colName }}
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr
                                        v-for="rowIdx in rowCount(
                                            selectQueryResult,
                                        )"
                                        :key="rowIdx"
                                    >
                                        <td
                                            v-for="[
                                                ,
                                                values,
                                            ] in selectQueryResult"
                                            :key="values[rowIdx - 1]"
                                        >
                                            <span class="cell-value">{{
                                                values[rowIdx - 1]
                                            }}</span>
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>
                </Transition>
            </div>
            <footer class="app-footer">
                <a
                    href="https://github.com/AstraBert/squite"
                    class="github-link"
                    target="_blank"
                >
                    <svg viewBox="0 -1 16 16" fill="currentColor">
                        <path
                            d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"
                        />
                    </svg>
                    GitHub Repository
                </a>
            </footer>
        </main>
    </div>
</template>

<style>
@import url("https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500&family=Geist:wght@300;400;500;600&display=swap");

*,
*::before,
*::after {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

:root {
    --bg: #0d0d10;
    --bg-panel: #131318;
    --bg-elevated: #1a1a22;
    --bg-input: #0f0f14;
    --border: rgba(255, 255, 255, 0.07);
    --border-subtle: rgba(255, 255, 255, 0.04);
    --text: #e8e8f0;
    --text-browse: #c9ffd5;
    --text-muted: #6b6b80;
    --accent: #3b82f6;
    --accent-glow: rgba(59, 130, 246, 0.25);
    --accent-hover: #60a5fa;
    --danger: #ef4444;
    --danger-bg: rgba(239, 68, 68, 0.08);
    --success: #22c55e;
    --success-bg: rgba(34, 197, 94, 0.08);
    --warning: #f59e0b;
    --radius: 8px;
    --radius-sm: 5px;
    --font-body: "Geist", system-ui, sans-serif;
    --font-mono: "JetBrains Mono", "Fira Code", monospace;
}

html,
body,
#app {
    height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: var(--font-body);
    font-size: 14px;
    line-height: 1.6;
    -webkit-font-smoothing: antialiased;
}

.app {
    display: flex;
    height: 100vh;
    overflow: hidden;
}

.app-footer {
    margin-top: auto;
    padding: 16px 28px;
    border-top: 1px solid var(--border);
    display: flex;
    justify-content: center;
}

.github-link svg {
    width: 18px;
    height: 18px;
    color: var(--text);
}
.github-link {
    color: var(--text);
    font-size: 19px;
}
.github-link:hover {
    color: var(--text);
}

/* ─── Main ────────────────────────────────────── */
.main {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    background: var(--bg);
}

.topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 18px 28px;
    border-bottom: 1px solid var(--border);
    position: sticky;
    top: 0;
    background: var(--bg);
    z-index: 10;
}

.page-title {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.3px;
    color: var(--text);
}

.topbar-actions {
    display: flex;
    align-items: center;
    gap: 16px;
}

/* Toggle */
.toggle-row {
    display: flex;
    align-items: center;
    gap: 9px;
    cursor: pointer;
    user-select: none;
}

.toggle-switch {
    width: 36px;
    height: 20px;
    border-radius: 10px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    position: relative;
    transition:
        background 0.2s,
        border-color 0.2s;
}

.toggle-switch.active {
    background: var(--warning);
    border-color: var(--warning);
}

.toggle-thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: white;
    transition: transform 0.2s;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.4);
}

.toggle-switch.active .toggle-thumb {
    transform: translateX(16px);
}

.toggle-label {
    font-size: 13px;
    color: var(--text);
}

/* ─── Workspace ───────────────────────────────── */
.workspace {
    padding: 24px 28px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    max-width: 960px;
}

/* Panels */
.panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
}

.field-label {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0.02em;
    color: var(--text);
    text-transform: uppercase;
}

.field-label svg {
    width: 14px;
    height: 14px;
}

.field-hint {
    margin-left: auto;
    font-size: 11px;
    color: var(--text);
    font-family: var(--font-mono);
    text-transform: none;
    letter-spacing: 0;
}

/* DB Path Row */
.db-path-row {
    display: flex;
    gap: 8px;
}

.path-input {
    flex: 1;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 9px 14px;
    font-family: var(--font-mono);
    font-size: 12.5px;
    color: var(--text);
    outline: none;
    transition:
        border-color 0.15s,
        box-shadow 0.15s;
}

.path-input::placeholder {
    color: var(--text-muted);
}
.path-input:focus {
    border-color: rgba(59, 130, 246, 0.4);
    box-shadow: 0 0 0 3px var(--accent-glow);
}

.browse-btn {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 9px 16px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text);
    font-family: var(--font-body);
    font-size: 13px;
    cursor: pointer;
    transition:
        background 0.15s,
        color 0.15s,
        border-color 0.15s;
    white-space: nowrap;
}

.browse-btn svg {
    width: 14px;
    height: 14px;
}
.browse-btn:hover {
    background: var(--bg-elevated);
    color: var(--text-browse);
    border-color: rgba(255, 255, 255, 0.15);
}

/* SQL Editor */
.editor-wrapper {
    display: flex;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
    transition:
        border-color 0.15s,
        box-shadow 0.15s;
}

.editor-wrapper:focus-within {
    border-color: rgba(59, 130, 246, 0.4);
    box-shadow: 0 0 0 3px var(--accent-glow);
}

.editor-gutter {
    display: flex;
    flex-direction: column;
    padding: 12px 0;
    width: 40px;
    align-items: flex-end;
    background: rgba(0, 0, 0, 0.15);
    border-right: 1px solid var(--border-subtle);
    user-select: none;
}

.editor-gutter span {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: white;
    line-height: 1.6;
    padding: 0 10px;
}

.sql-editor {
    flex: 1;
    resize: none;
    min-height: 100px;
    padding: 12px 14px;
    background: transparent;
    border: none;
    outline: none;
    font-family: var(--font-mono);
    font-size: 13px;
    color: var(--text);
    line-height: 1.6;
}

.sql-editor::placeholder {
    color: var(--text-muted);
}

/* Actions */
.actions-row {
    display: flex;
    gap: 8px;
}

.run-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 22px;
    background: var(--accent);
    border: none;
    border-radius: var(--radius);
    color: white;
    font-family: var(--font-body);
    font-size: 13.5px;
    font-weight: 500;
    cursor: pointer;
    transition:
        background 0.15s,
        opacity 0.15s,
        box-shadow 0.15s;
    box-shadow: 0 0 0 0 var(--accent-glow);
}

.run-btn svg {
    width: 14px;
    height: 14px;
}
.run-btn:hover:not(:disabled) {
    background: var(--accent-hover);
    box-shadow: 0 4px 16px var(--accent-glow);
}
.run-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
}
.run-btn--modify {
    background: var(--warning);
}
.run-btn--modify:hover:not(:disabled) {
    background: #fbbf24;
    box-shadow: 0 4px 16px rgba(245, 158, 11, 0.3);
}

.clear-btn {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 10px 16px;
    background: #ed4311;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: white;
    font-family: var(--font-body);
    font-size: 13.5px;
    cursor: pointer;
    transition:
        background 0.15s,
        color 0.15s,
        border-color 0.15s;
}

.clear-btn svg {
    width: 13px;
    height: 13px;
}
.clear-btn:hover:not(:disabled) {
    background: #f03702;
    color: var(--text);
    border-color: rgba(255, 255, 255, 0.15);
}
.clear-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
}

/* Spinner */
@keyframes spin {
    to {
        transform: rotate(360deg);
    }
}
.spin {
    animation: spin 0.8s linear infinite;
}

/* ─── Result Panels ───────────────────────────── */
.result-panel {
    border-radius: var(--radius);
    border: 1px solid var(--border);
    overflow: hidden;
}

.result-header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    border-bottom: 1px solid var(--border);
}

.result-header svg {
    width: 14px;
    height: 14px;
}

.result-panel--error .result-header {
    color: var(--danger);
    background: var(--danger-bg);
}
.result-panel--success .result-header {
    color: var(--success);
    background: var(--success-bg);
}
.result-panel--table .result-header {
    color: var(--text-muted);
    background: var(--bg-panel);
}

.row-badge {
    margin-left: auto;
    background: var(--bg-elevated);
    color: var(--text);
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 20px;
    letter-spacing: 0;
    text-transform: none;
    font-weight: 400;
}

.error-text {
    padding: 14px 16px;
    font-family: var(--font-mono);
    font-size: 12.5px;
    color: var(--danger);
    background: var(--bg-panel);
    white-space: pre-wrap;
    word-break: break-all;
}

.success-detail {
    padding: 14px 16px;
    font-size: 14px;
    color: var(--text);
    background: var(--bg-panel);
}

/* Table */
.table-scroll {
    overflow-x: auto;
    background: var(--bg-panel);
}

.data-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
}

.data-table th {
    padding: 9px 16px;
    text-align: left;
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-muted);
    background: var(--bg-elevated);
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
    letter-spacing: 0.02em;
}

.data-table td {
    padding: 8px 16px;
    border-bottom: 1px solid var(--border-subtle);
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 12.5px;
}

.data-table tr:last-child td {
    border-bottom: none;
}
.data-table tr:hover td {
    background: rgba(255, 255, 255, 0.02);
}

.cell-value {
    display: inline-block;
    max-width: 360px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    vertical-align: middle;
}

/* ─── Transitions ─────────────────────────────── */
.fade-up-enter-active {
    transition:
        opacity 0.2s ease,
        transform 0.2s ease;
}
.fade-up-enter-from {
    opacity: 0;
    transform: translateY(8px);
}
</style>

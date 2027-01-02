/** @param {string} id @returns {any} */
const $ = (id) => document.getElementById(id);

const LINE = 20; // px, as in style.css
const PAD = 8;
/** Above this many characters, colors and the search for relevant settings are left out. */
const DETAIL_LIMIT = 200000;
const RELEVANT_LIMIT = 60000;

const OPTIONS = GROUPS.flatMap((g) => g.options);
const STANDARD = Object.fromEntries(OPTIONS.map((o) => [o.id, o.standard]));

const VALUE_NAMES = {
  upper: "대문자",
  lower: "소문자",
  preserve: "원본 그대로",
  "comma-style": { trailing: "줄 끝", leading: "줄 앞" },
  "on-style": { trailing: "ON 뒤에서 줄바꿈", leading: "ON 앞에서 줄바꿈" },
  "then-style": { indented: "다음 줄, WHEN보다 안쪽", aligned: "다음 줄, WHEN과 같은 위치", trailing: "조건 끝에 두고 값을 다음 줄에" },
};

const EXAMPLES = [
  {
    name: "CTE와 조인",
    sql: `with paid as (select o.user_id, count(*) cnt, sum(o.amount) total from orders o where o.status='paid' and o.dt between date '2026-01-01' and date '2026-03-31' group by 1)
select u.id, u.name, p.cnt, p.total, case when p.total>=1000000 and p.cnt>=10 then 'vip' when p.total>=100000 then 'regular' else 'new' end grade,
row_number() over (partition by u.country order by p.total desc nulls last) rn -- 나라별 순위
from users u left join paid p on u.id=p.user_id and u.deleted_at is null where u.country in ('KR','JP','US') and (u.age != 0 or u.age is null) order by 4 desc limit 100`,
  },
  {
    name: "테이블 만들기와 MERGE",
    sql: `create table if not exists hive.mart.daily (id bigint not null comment '사용자', cnt int, tags array<varchar>, dt date) with (format='PARQUET', partitioned_by=array['dt']);
merge into mart.daily t using staging.daily s on t.id=s.id and t.dt=s.dt when matched and s.cnt=0 then delete when matched then update set cnt=s.cnt when not matched then insert (id,cnt,dt) values (s.id,s.cnt,s.dt);`,
  },
  {
    name: "문법 오류가 있는 SQL",
    sql: `select id, name from users where id=1;
select id, from orders where id=1;
select count(*) from orders`,
  },
];

/** Shown while the input is empty, with its result, so that the settings have something to act on. */
const SAMPLE = `select u.id, u.name, sum(o.amount) total,
count(*) filter (where o.status in ('paid','sent')) cnt
from users u left join orders o on u.id=o.user_id
where u.joined_at>=date '2026-01-01' and u.age!=0
group by 1,2 order by 3 desc limit 10`;

const input = $("input");
const view = $("view");

/** localStorage may be blocked; then the settings last until the page is closed. */
const store = {
  get(/** @type {string} */ key) {
    try {
      return localStorage.getItem(`renkov.${key}`);
    } catch {
      return null;
    }
  },
  set(/** @type {string} */ key, /** @type {string} */ value) {
    try {
      localStorage.setItem(`renkov.${key}`, value);
    } catch {}
  },
};

let renkov;
let options = { ...STANDARD };
let result = { text: "", problems: [] };
/** The text in the result pane: the result, or that of the sample. */
let shown = "";
let file = { name: "query.sql", crlf: false };
let nextProblem = 0;
/** The result that the marked lines are compared with. */
let marked = { number: "", text: "" };

// Settings

/** The value if it is allowed for the option, otherwise undefined. */
function accept(option, value) {
  if (option.values) return option.values.includes(value) ? value : undefined;
  if (typeof option.standard === "boolean") {
    return { true: true, false: false }[String(value)];
  }
  const n = /^\d+$/.test(String(value)) ? Number(value) : NaN;
  return n >= option.min && n <= option.max ? n : undefined;
}

const changedOptions = () => OPTIONS.filter((o) => options[o.id] !== o.standard);

function loadOptions() {
  try {
    const saved = JSON.parse(store.get("options") ?? "{}");
    for (const o of OPTIONS) options[o.id] = accept(o, saved[o.id]) ?? o.standard;
  } catch {}
}

/** @param {Record<string, unknown>} changes */
function setOptions(changes) {
  // While a number moves step by step, the marks show what it changed since the first step.
  const number = Object.keys(changes).length === 1 && OPTIONS.find((o) => o.id in changes && o.max)?.id;
  if (!number || number !== marked.number) marked = { number, text: shown };
  Object.assign(options, changes);
  store.set("options", JSON.stringify(Object.fromEntries(changedOptions().map((o) => [o.id, options[o.id]]))));
  showOptions();
  format(true);
}

const element = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};

/** Text with `code` in backticks. */
const withCode = (text) => text.split("`").map((part, i) => (i % 2 ? element("code", { textContent: part }) : part));

const rows = new Map();

function buildOptions() {
  for (const group of GROUPS) {
    const set = element("fieldset", {}, element("legend", { textContent: group.title }));
    for (const o of group.options) {
      const id = `option-${o.id}`;
      const flag = typeof o.standard === "boolean";
      let control;
      if (flag) {
        control = element("input", { type: "checkbox", id });
        control.onchange = () => setOptions({ [o.id]: control.checked });
      } else if (o.values) {
        const names = VALUE_NAMES[o.id] ?? VALUE_NAMES;
        control = element("select", { id }, ...o.values.map((v) => element("option", { value: v, textContent: names[v] })));
        control.onchange = () => setOptions({ [o.id]: control.value });
      } else {
        control = element("input", { type: "number", id, min: o.min, max: o.max, step: 1 });
        control.oninput = () => {
          const value = accept(o, control.value);
          control.setAttribute("aria-invalid", String(value === undefined));
          if (value !== undefined) setOptions({ [o.id]: value });
        };
        control.onblur = showOptions;
      }
      const label = element("label", { htmlFor: id }, ...(flag ? [control, element("span", { textContent: o.label })] : [o.label]));
      const undo = element("button", { type: "button", className: "undo", textContent: "↺", title: "기본값으로 되돌리기", hidden: true });
      undo.setAttribute("aria-label", `${o.label}: 기본값으로 되돌리기`);
      undo.onclick = () => {
        setOptions({ [o.id]: o.standard });
        control.focus();
      };
      const text = element("div", { className: "text", id: `${id}-text`, hidden: true }, ...withCode(o.text), element("code", { className: "name", textContent: o.name }));
      const about = element("button", { type: "button", className: "about", textContent: "?" });
      about.setAttribute("aria-label", `${o.label} 설명`);
      about.setAttribute("aria-expanded", "false");
      about.setAttribute("aria-controls", text.id);
      about.onclick = () => {
        text.hidden = !text.hidden;
        about.setAttribute("aria-expanded", String(!text.hidden));
      };
      const row = element("div", { className: `option${flag ? " flag" : VALUE_NAMES[o.id] && o.id !== "comma-style" ? " wide" : ""}` }, label, undo);
      if (!flag) row.append(control);
      row.append(about, text);
      rows.set(o.id, { row, control, undo, relevant: true });
      set.append(row);
    }
    $("options").append(set);
  }
  $("all-count").textContent = OPTIONS.length;
}

function showOptions() {
  for (const o of OPTIONS) {
    const { row, control, undo } = rows.get(o.id);
    const value = options[o.id];
    if (typeof value === "boolean") {
      control.checked = value;
    } else if (control.value !== String(value)) {
      control.value = value;
    }
    if (control !== document.activeElement || accept(o, control.value) !== undefined) control.removeAttribute("aria-invalid");
    row.classList.toggle("changed", value !== o.standard);
    undo.hidden = value === o.standard;
  }
  $("reset").disabled = changedOptions().length === 0;
  const width = options["line-width"];
  $("width").value = width;
  $("width").setAttribute("aria-valuetext", `${width}칸`);
  $("width-value").textContent = width;
  for (const e of [$("ruler"), $("sheet")]) e.style.setProperty("--col", width);
  // The handle stays at the end of the ruler for wider lines.
  $("width-value").style.setProperty("--col", String(Math.min(width, 200)));
  for (const tick of $("ticks").querySelectorAll("span")) {
    tick.classList.toggle("near", Math.abs(tick.dataset.at - Math.min(width, 200)) < 5);
  }
  $("output").style.setProperty("--tab", options["indent-width"]);
  filterOptions();
}

function filterOptions() {
  const relevantOnly = document.querySelector('input[name="filter"]:checked').value === "relevant";
  for (const o of OPTIONS) {
    const { row, relevant } = rows.get(o.id);
    // A changed setting stays in reach even if it has no effect right now.
    row.hidden = relevantOnly && !relevant && options[o.id] === o.standard;
  }
  for (const set of $("options").children) set.hidden = ![...set.querySelectorAll(".option")].some((r) => !r.hidden);
}

let relevantRun = 0;

/** Finds the settings that would change the result by trying all of them. */
function findRelevant() {
  const run = ++relevantRun;
  const text = input.value;
  const finish = (relevant) => {
    for (const o of OPTIONS) rows.get(o.id).relevant = !relevant || relevant.has(o.id);
    $("relevant-count").textContent = relevant ? relevant.size : "";
    for (const radio of document.querySelectorAll('input[name="filter"]')) radio.disabled = !relevant;
    filterOptions();
  };
  if (!text.trim() || text.length > RELEVANT_LIMIT) {
    finish(undefined);
    return;
  }
  const relevant = new Set();
  const queue = OPTIONS.flatMap((o) => {
    const values = o.values ?? (typeof o.standard === "boolean" ? [true, false] : o.id === "line-width" ? [40, 200] : [1, 2]);
    return values.filter((v) => v !== options[o.id]).map((v) => [o.id, v]);
  });
  const step = () => {
    if (run !== relevantRun) return;
    const end = performance.now() + 10;
    while (queue.length && performance.now() < end) {
      const [id, value] = queue.pop();
      if (!relevant.has(id) && renkov.format(text, { ...options, [id]: value }).text !== result.text) relevant.add(id);
    }
    if (queue.length) {
      setTimeout(step);
    } else {
      finish(relevant);
    }
  };
  setTimeout(step, 250);
}

// Formatting

const escapeHtml = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;");

const TOKEN = /--[^\n]*|\/\*[^]*?\*\/|'(?:[^']|'')*'|"(?:[^"]|"")*"|\$\$[^]*?\$\$|\{\{[^]*?\}\}|\{%[^]*?%\}|\d[\w.]*|[a-z_][\w$]*/gi;

/** The result as HTML. Only the parser knows what a word is, so three more runs put one kind
 *  of word each in upper case. Statements with a syntax error never change and get no colors. */
function highlight(source, text) {
  const kinds = ["keyword-case", "type-case", "function-case"];
  const variants = kinds.map((kind) => {
    const cases = Object.fromEntries(kinds.map((k) => [k, k === kind ? "upper" : "lower"]));
    return renkov.format(source, { ...options, ...cases }).text;
  });
  const comparable = variants.every((v) => v.length === text.length);
  let html = "";
  let end = 0;
  for (const match of text.matchAll(TOKEN)) {
    const [token] = match;
    const at = match.index;
    let kind = "";
    if (token.startsWith("--")) {
      kind = /^-- \[renkov error\]/.test(token) ? "e" : /^-- renkov:/.test(token) ? "d" : "c";
    } else if (token.startsWith("/*")) {
      kind = "c";
    } else if (token[0] === "'") {
      kind = "s";
    } else if (/\d/.test(token[0])) {
      kind = "n";
    } else if (comparable && /[a-z]/i.test(token)) {
      const [k, t, f] = variants.map((v) => v.slice(at, at + token.length));
      kind = k === t && t === f ? "" : t === f ? "k" : k === f ? "t" : "f";
    }
    if (kind) {
      html += `${escapeHtml(text.slice(end, at))}<span class="${kind}">${escapeHtml(token)}</span>`;
      end = at + token.length;
    }
  }
  return html + escapeHtml(text.slice(end));
}

/** The indexes of the lines in `after` that are not in `before`. */
function changedLines(before, after) {
  const a = before.split("\n");
  const b = after.split("\n");
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let tail = 0;
  while (tail < a.length - start && tail < b.length - start && a[a.length - 1 - tail] === b[b.length - 1 - tail]) tail++;
  const n = a.length - tail - start;
  const m = b.length - tail - start;
  const changed = [];
  if (n * m > 4e6) {
    for (let j = 0; j < m; j++) changed.push(start + j);
    return changed;
  }
  // The longest common subsequence.
  const w = m + 1;
  const length = new Uint16Array((n + 1) * w);
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      length[i * w + j] =
        a[start + i] === b[start + j] ? length[(i + 1) * w + j + 1] + 1 : Math.max(length[(i + 1) * w + j], length[i * w + j + 1]);
    }
  }
  for (let i = 0, j = 0; j < m; ) {
    if (i < n && a[start + i] === b[start + j]) {
      i++;
      j++;
    } else if (i < n && length[(i + 1) * w + j] >= length[i * w + j + 1]) {
      i++;
    } else {
      changed.push(start + j++);
    }
  }
  return changed;
}

/** @param {number[]} lines */
function markLines(lines) {
  const marks = [];
  for (const line of lines) {
    const last = marks.at(-1);
    if (last && last.end === line) last.end++;
    else marks.push({ start: line, end: line + 1 });
  }
  $("marks").replaceChildren(
    ...marks.map(({ start, end }) => {
      const mark = element("i");
      mark.style.top = `${PAD + start * LINE}px`;
      mark.style.height = `${(end - start) * LINE}px`;
      return mark;
    }),
  );
}

const lineCount = (text) => text.split("\n").length;
const numbers = (count) => Array.from({ length: count }, (_, i) => i + 1).join("\n");

function fail(error) {
  console.error(error);
  $("sheet").hidden = true;
  shown = "";
  $("failure").hidden = false;
  $("failure").textContent = `포맷하지 못했습니다. 입력한 SQL은 그대로 있습니다. (${error.message ?? error})`;
  $("copy").disabled = $("save").disabled = true;
  $("output-status").textContent = "";
}

/** @param {boolean} [settingsChanged] mark what the new settings changed */
function format(settingsChanged = false) {
  if (!renkov) return;
  const source = input.value;
  const empty = !source.trim();
  $("clear").disabled = !source;
  const previous = shown;
  if (!settingsChanged) marked = { number: "", text: "" };
  try {
    result = empty ? { text: "", problems: [] } : renkov.format(source, options);
    $("failure").hidden = true;
    $("examples").hidden = !!source;
    $("sheet").hidden = false;
    $("sheet").classList.toggle("sample", empty);
    shown = empty ? renkov.format(SAMPLE, options).text : result.text;
    $("copy").disabled = $("save").disabled = empty;
    if (shown !== previous) {
      if (shown.length > DETAIL_LIMIT) $("output").textContent = shown;
      else $("output").innerHTML = highlight(empty ? SAMPLE : source, shown);
    }
  } catch (error) {
    result = { text: "", problems: [] };
    fail(error);
    return;
  }
  const changed = settingsChanged && marked.text ? changedLines(marked.text, shown) : [];
  markLines(changed);
  const count = lineCount(shown);
  $("output-gutter").textContent = numbers(count);
  $("output-status").textContent = changed.length
    ? `${count}줄 중 ${changed.length}줄 바뀜`
    : empty
      ? "예시 SQL의 결과"
      : result.text === source
        ? `${count}줄, 입력과 같음`
        : `${count}줄`;
  alignRuler();
  const first = changed[0] * LINE;
  if (changed.length && !changed.some((l) => l * LINE >= view.scrollTop && (l + 2) * LINE <= view.scrollTop + view.clientHeight)) {
    view.scrollTop = first - view.clientHeight / 3;
  }
  nextProblem = 0;
  showInput();
  findRelevant();
}

/** The line numbers of the result may take more room than usual. */
function alignRuler() {
  const width = $("sheet").hidden ? 48 : $("sheet").firstElementChild.offsetWidth;
  for (const e of [$("ruler"), $("sheet")]) e.style.setProperty("--gutter", `${width}px`);
  showFindWidth();
}

const lineOf = (text, offset) => lineCount(text.slice(0, offset));

function showInput() {
  const text = input.value;
  const lines = numbers(lineCount(text)).split("\n");
  const { problems } = result;
  for (const p of problems) {
    const i = lineOf(text, p.original) - 1;
    if (!lines[i].startsWith("<")) lines[i] = `<b>${lines[i]}</b>`;
  }
  $("input-gutter").innerHTML = lines.join("\n");
  $("input-gutter").scrollTop = input.scrollTop;
  const status = $("input-status");
  status.classList.toggle("bad", problems.length > 0);
  if (problems.length) {
    // The comment in the result says what is wrong, unless there is none.
    const message = result.text.includes("-- [renkov error]") ? "" : `: ${problems[0].message}`;
    status.textContent = `문법 오류로 포맷하지 못한 문장 ${problems.length}개${message}`;
  } else {
    const open = matchMedia("(pointer: coarse)").matches ? "파일을 여세요" : "파일을 끌어다 놓으세요";
    status.textContent = text ? `${lines.length}줄` : `SQL을 붙여 넣거나 ${open}`;
  }
  status.title = problems.length ? status.textContent : "";
  $("next-error").hidden = !problems.length;
}

$("next-error").onclick = () => {
  const p = result.problems[nextProblem++ % result.problems.length];
  const text = input.value;
  const before = text.slice(0, p.original);
  input.focus();
  input.setSelectionRange(p.original, p.original + Math.max(1, p.end - p.start));
  input.scrollTop = (lineCount(before) - 1) * LINE - input.clientHeight / 2;
  input.scrollLeft = Math.max(0, (before.length - before.lastIndexOf("\n")) * 7 - input.clientWidth / 2);
};

let timer = 0;
input.oninput = () => {
  clearTimeout(timer);
  // The errors of the last result no longer fit the text.
  $("clear").disabled = !input.value;
  timer = setTimeout(() => format(), input.value.length > DETAIL_LIMIT ? 400 : 80);
};
input.onscroll = () => {
  $("input-gutter").scrollTop = input.scrollTop;
};
view.onscroll = () => {
  $("ruler").style.transform = `translateX(${-view.scrollLeft}px)`;
  showFindWidth();
};

/** How far the handle is beyond the right edge of the result, in px. */
const handleBeyond = () => $("width-value").getBoundingClientRect().right + 12 - view.getBoundingClientRect().left - view.clientWidth;

/** Offers a way to the handle where the result is too narrow to show it. */
function showFindWidth() {
  $("find-width").textContent = `줄 너비 ${options["line-width"]}`;
  $("find-width").hidden = $("sheet").hidden || handleBeyond() < 1;
}
$("find-width").onclick = () => {
  view.scrollLeft += Math.ceil(handleBeyond());
  $("width").focus();
};

/** Replaces the input so that Ctrl+Z brings the old text back. */
function setInput(text) {
  input.focus();
  input.select();
  if (text.length > DETAIL_LIMIT || !document.execCommand(text ? "insertText" : "delete", false, text)) input.value = text;
  input.setSelectionRange(0, 0);
  input.scrollTop = 0;
  view.scrollTop = 0;
  clearTimeout(timer);
  format();
}

// Files

async function openFile(chosen) {
  if (!chosen) return;
  try {
    const bytes = await chosen.arrayBuffer();
    let text;
    try {
      text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch {
      text = new TextDecoder("euc-kr").decode(bytes);
    }
    file = { name: chosen.name, crlf: text.includes("\r\n") };
    setInput(text.replace(/\r\n?/g, "\n"));
  } catch (error) {
    $("input-status").textContent = `${chosen.name} 파일을 읽지 못했습니다`;
    console.error(error);
  }
}

$("open").onclick = () => $("file").click();
$("file").onchange = async () => {
  await openFile($("file").files[0]);
  $("file").value = "";
};
$("clear").onclick = () => {
  file = { name: "query.sql", crlf: false };
  setInput("");
};
$("save").onclick = () => {
  format();
  const text = file.crlf ? result.text.replace(/\n/g, "\r\n") : result.text;
  const url = URL.createObjectURL(new Blob([text], { type: "application/sql" }));
  element("a", { href: url, download: file.name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
};

let dragDepth = 0;
const carriesFile = (e) => e.dataTransfer?.types.includes("Files");
addEventListener("dragenter", (e) => {
  if (carriesFile(e)) document.body.classList.toggle("dropping", ++dragDepth > 0);
});
addEventListener("dragleave", (e) => {
  if (carriesFile(e)) document.body.classList.toggle("dropping", --dragDepth > 0);
});
addEventListener("dragover", (e) => {
  if (carriesFile(e)) e.preventDefault();
});
addEventListener("drop", (e) => {
  if (!carriesFile(e)) return;
  e.preventDefault();
  dragDepth = 0;
  document.body.classList.remove("dropping");
  openFile(e.dataTransfer.files[0]);
});

// Copying

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // Without permission for the clipboard, the older way may still work.
    const focused = document.activeElement;
    const area = element("textarea", { value: text });
    (document.querySelector("dialog[open]") ?? document.body).append(area);
    area.select();
    const done = document.execCommand("copy");
    area.remove();
    focused?.focus();
    return done;
  }
}

/** Says on the button itself whether it worked. */
async function copyWith(label, text) {
  const name = (label.dataset.name ??= label.textContent);
  label.textContent = $("announcement").textContent = (await copyText(text)) ? "복사했습니다" : "복사하지 못했습니다";
  clearTimeout(label.timer);
  label.timer = setTimeout(() => {
    label.textContent = name;
    $("announcement").textContent = "";
  }, 1600);
}

function copyResult() {
  clearTimeout(timer);
  format();
  if (result.text) copyWith($("copy-text"), result.text);
}
$("copy").onclick = copyResult;

addEventListener("keydown", (e) => {
  if (document.querySelector("dialog[open]")) return;
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    copyResult();
  } else if (e.key === "a" && (e.ctrlKey || e.metaKey) && document.activeElement === view && result.text) {
    e.preventDefault();
    getSelection()?.selectAllChildren($("output"));
  } else if (e.key === "Escape" && narrow.matches && !$("main").classList.contains("no-settings")) {
    toggleSettings(false);
  }
});

// Ctrl+V works everywhere, not only with the cursor in the input.
addEventListener("paste", (e) => {
  if (/^(TEXTAREA|INPUT)$/.test(document.activeElement?.tagName ?? "") || document.querySelector("dialog[open]")) return;
  const text = e.clipboardData?.getData("text/plain");
  if (text) {
    e.preventDefault();
    setInput(text.replace(/\r\n?/g, "\n"));
  }
});

// Layout

const narrow = matchMedia("(max-width: 1024px)");

function toggleSettings(open) {
  $("main").classList.toggle("no-settings", !open);
  $("settings-toggle").setAttribute("aria-expanded", String(open));
  layOut();
  if (!narrow.matches) store.set("settings", open ? "open" : "closed");
  else if (open) $("settings-close").focus();
  else $("settings-toggle").focus();
}
$("settings-toggle").onclick = () => toggleSettings($("main").classList.contains("no-settings"));
$("settings-close").onclick = () => toggleSettings(false);

/** Fits the layout to the window and to the open or closed settings. */
function layOut() {
  // On narrow screens the settings cover the page, so nothing behind them may take the focus.
  const covered = narrow.matches && !$("main").classList.contains("no-settings");
  for (const e of [document.querySelector(".bar"), $("input-pane"), $("output-pane"), document.querySelector("footer")]) e.inert = covered;
  const saved = Number(store.get("split"));
  if (saved) {
    split(saved);
  } else if (!narrow.matches) {
    // The result gets room for the default line width, if the input keeps a quarter.
    const room = $("output-pane").getBoundingClientRect().right;
    split(Math.max(25, Math.min(38, 100 - ((codeWidth(80) + 90) / room) * 100)));
  }
  showFindWidth();
}

/** The width of a text in the code font, in px. */
function codeWidth(columns) {
  const probe = element("span", { textContent: "0".repeat(columns), className: "spoken" });
  probe.style.cssText = "width: auto; font: var(--mono)";
  document.body.append(probe);
  const { width } = probe.getBoundingClientRect();
  probe.remove();
  return width;
}

/** @param {number} percent of the room for both panes */
function split(percent) {
  const value = Math.round(Math.min(70, Math.max(20, percent)));
  $("main").style.setProperty("--split", `${value}fr`);
  $("main").style.setProperty("--rest", `${100 - value}fr`);
  $("splitter").setAttribute("aria-valuenow", String(value));
  showFindWidth();
}
function saveSplit(percent) {
  split(percent);
  store.set("split", $("splitter").getAttribute("aria-valuenow"));
}
addEventListener("resize", layOut);
$("splitter").onpointerdown = (e) => $("splitter").setPointerCapture(e.pointerId);
$("splitter").onpointermove = (e) => {
  if (!$("splitter").hasPointerCapture(e.pointerId)) return;
  const left = $("input-pane").getBoundingClientRect().left;
  const right = $("output-pane").getBoundingClientRect().right;
  saveSplit(((e.clientX - left) / (right - left)) * 100);
};
$("splitter").onkeydown = (e) => {
  const step = { ArrowLeft: -2, ArrowRight: 2 }[e.key];
  if (!step) return;
  e.preventDefault();
  saveSplit(Number($("splitter").getAttribute("aria-valuenow")) + step);
};

function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  $("theme").textContent = theme === "dark" ? "밝은 화면" : "어두운 화면";
}
$("theme").onclick = () => {
  const theme = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  store.set("theme", theme);
  setTheme(theme);
};

for (let at = 10; at <= 200; at += 5) {
  const tick = element("i", { className: at % 10 ? "" : "major" });
  tick.style.setProperty("--at", String(at));
  $("ticks").append(tick);
  if (at % 20 === 0) {
    const text = element("span", { textContent: at });
    text.dataset.at = String(at);
    text.style.setProperty("--at", String(at));
    $("ticks").append(text);
  }
}
let frame = 0;
$("width").oninput = () => {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(() => setOptions({ "line-width": Number($("width").value) }));
};
$("reset").onclick = () => setOptions(STANDARD);
for (const radio of document.querySelectorAll('input[name="filter"]')) radio.onchange = filterOptions;

// Moving settings

function exported(target) {
  const changed = changedOptions().filter((o) => target === "vscode" || o.id !== "add-semicolon" || target === "cli");
  const lines = {
    vscode: () => changed.map((o) => `"renkov.${o.name}": ${JSON.stringify(options[o.id])},`).join("\n"),
    dbeaver: () => changed.map((o) => `${o.id}=${options[o.id]}`).join("\n"),
    cli: () => changed.map((o) => `--${o.id} ${options[o.id]}`).join(" "),
  };
  return lines[target]();
}

const HINTS = {
  vscode: "settings.json의 중괄호 안에 붙여 넣습니다.",
  dbeaver: "홈 폴더의 renkov.properties 파일에 붙여 넣습니다. 빠진 ; 넣기는 DBeaver에서 따로 정해야 해서 옮기지 않습니다.",
  cli: "renkov 명령 뒤에 붙입니다.",
};

function showExport() {
  const target = document.querySelector('input[name="target"]:checked').value;
  const text = exported(target);
  $("export").value = text;
  $("export").hidden = $("export-copy").hidden = !text;
  $("export-hint").textContent = text ? HINTS[target] : "기본값에서 바꾼 설정이 없어 옮길 것이 없습니다.";
}
for (const radio of document.querySelectorAll('input[name="target"]')) radio.onchange = showExport;
$("transfer-open").onclick = () => {
  $("import").value = $("import-status").textContent = "";
  $("import-apply").disabled = true;
  showExport();
  $("transfer").showModal();
};
$("export-copy").onclick = () => copyWith($("export-copy"), $("export").value);

/** Reads all three forms of `exported`. */
function imported(text) {
  const found = {};
  const byName = new Map(OPTIONS.flatMap((o) => [[o.id, o], [o.name, o]]));
  for (const line of text.split("\n")) {
    if (/^\s*(#|!|\/\/)/.test(line)) continue;
    for (const [, name, value] of line.matchAll(/([a-z][\w-]*)"?\s*[=:\s]\s*"?([\w]+)/gi)) {
      const option = byName.get(name);
      const accepted = option && accept(option, value);
      if (accepted !== undefined) found[option.id] = accepted;
    }
  }
  return found;
}
$("import").oninput = () => {
  const count = Object.keys(imported($("import").value)).length;
  $("import-apply").disabled = count === 0;
  $("import-status").textContent = count ? `설정 ${count}개를 찾았습니다` : $("import").value.trim() ? "Renkov 설정을 찾지 못했습니다" : "";
};
$("import-apply").onclick = () => {
  setOptions({ ...STANDARD, ...imported($("import").value) });
  $("transfer").close();
};

for (const button of document.querySelectorAll("dialog .close")) button.onclick = () => button.closest("dialog").close();

// Start

// The tab follows the browser's theme, not the page's.
const favicon = document.querySelector('link[rel="icon"]');
const lightFavicon = favicon.href;
const darkTabs = matchMedia("(prefers-color-scheme: dark)");
const setFavicon = () => (favicon.href = darkTabs.matches ? favicon.dataset.dark : lightFavicon);
darkTabs.onchange = setFavicon;
setFavicon();
setTheme(store.get("theme") ?? (darkTabs.matches ? "dark" : "light"));
if (narrow.matches || (store.get("settings") ?? (innerWidth < 1280 ? "closed" : "open")) === "closed") {
  $("main").classList.add("no-settings");
  $("settings-toggle").setAttribute("aria-expanded", "false");
}
input.placeholder = SAMPLE;
$("examples").append(
  ...EXAMPLES.map(({ name, sql }) => {
    const button = element("button", { type: "button", textContent: name });
    button.onclick = () => {
      file = { name: "query.sql", crlf: false };
      setInput(sql);
    };
    return button;
  }),
);
loadOptions();
buildOptions();
showOptions();
layOut();
showInput();

(async () => {
  try {
    const packed = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0));
    const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
    renkov = await Renkov.load(await new Response(stream).arrayBuffer());
  } catch (error) {
    fail(error);
    $("failure").textContent = `포맷터를 시작하지 못했습니다. 최신 Edge, Chrome, Firefox에서 열어 주세요. (${error.message ?? error})`;
    return;
  }
  format();
})();

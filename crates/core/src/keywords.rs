//! Trino keywords. Generated from Trino's `SqlBase.g4` by tools/gen_keywords.py.
//! The grammar is under the Apache License 2.0, see THIRD-PARTY-NOTICES.txt.

#![allow(dead_code)]

pub type Kw = u16;

/// Not a keyword.
pub const NO_KW: Kw = 0;

pub const ABSENT: Kw = 1;
pub const ADD: Kw = 2;
pub const ADMIN: Kw = 3;
pub const AFTER: Kw = 4;
pub const ALL: Kw = 5;
pub const ALTER: Kw = 6;
pub const ANALYZE: Kw = 7;
pub const AND: Kw = 8;
pub const ANY: Kw = 9;
pub const ARRAY: Kw = 10;
pub const AS: Kw = 11;
pub const ASC: Kw = 12;
pub const ASYMMETRIC: Kw = 13;
pub const AT: Kw = 14;
pub const AUTHORIZATION: Kw = 15;
pub const AUTO: Kw = 16;
pub const BEGIN: Kw = 17;
pub const BERNOULLI: Kw = 18;
pub const BETWEEN: Kw = 19;
pub const BOTH: Kw = 20;
pub const BRANCH: Kw = 21;
pub const BRANCHES: Kw = 22;
pub const BY: Kw = 23;
pub const CALL: Kw = 24;
pub const CALLED: Kw = 25;
pub const CASCADE: Kw = 26;
pub const CASE: Kw = 27;
pub const CAST: Kw = 28;
pub const CATALOG: Kw = 29;
pub const CATALOGS: Kw = 30;
pub const COLUMN: Kw = 31;
pub const COLUMNS: Kw = 32;
pub const COMMENT: Kw = 33;
pub const COMMIT: Kw = 34;
pub const COMMITTED: Kw = 35;
pub const CONDITIONAL: Kw = 36;
pub const CONSTRAINT: Kw = 37;
pub const COPARTITION: Kw = 38;
pub const CORRESPONDING: Kw = 39;
pub const COUNT: Kw = 40;
pub const CREATE: Kw = 41;
pub const CROSS: Kw = 42;
pub const CUBE: Kw = 43;
pub const CURRENT: Kw = 44;
pub const CURRENT_CATALOG: Kw = 45;
pub const CURRENT_DATE: Kw = 46;
pub const CURRENT_PATH: Kw = 47;
pub const CURRENT_ROLE: Kw = 48;
pub const CURRENT_SCHEMA: Kw = 49;
pub const CURRENT_TIME: Kw = 50;
pub const CURRENT_TIMESTAMP: Kw = 51;
pub const CURRENT_USER: Kw = 52;
pub const DATA: Kw = 53;
pub const DATE: Kw = 54;
pub const DAY: Kw = 55;
pub const DEALLOCATE: Kw = 56;
pub const DECLARE: Kw = 57;
pub const DEFAULT: Kw = 58;
pub const DEFINE: Kw = 59;
pub const DEFINER: Kw = 60;
pub const DELETE: Kw = 61;
pub const DENY: Kw = 62;
pub const DESC: Kw = 63;
pub const DESCRIBE: Kw = 64;
pub const DESCRIPTOR: Kw = 65;
pub const DETERMINISTIC: Kw = 66;
pub const DISTINCT: Kw = 67;
pub const DISTRIBUTED: Kw = 68;
pub const DO: Kw = 69;
pub const DOUBLE: Kw = 70;
pub const DROP: Kw = 71;
pub const ELSE: Kw = 72;
pub const ELSEIF: Kw = 73;
pub const EMPTY: Kw = 74;
pub const ENCODING: Kw = 75;
pub const END: Kw = 76;
pub const ERROR: Kw = 77;
pub const ESCAPE: Kw = 78;
pub const EXCEPT: Kw = 79;
pub const EXCLUDE: Kw = 80;
pub const EXCLUDING: Kw = 81;
pub const EXECUTE: Kw = 82;
pub const EXISTS: Kw = 83;
pub const EXPLAIN: Kw = 84;
pub const EXTRACT: Kw = 85;
pub const FAIL: Kw = 86;
pub const FALSE: Kw = 87;
pub const FAST: Kw = 88;
pub const FETCH: Kw = 89;
pub const FILTER: Kw = 90;
pub const FINAL: Kw = 91;
pub const FIRST: Kw = 92;
pub const FOLLOWING: Kw = 93;
pub const FOR: Kw = 94;
pub const FORMAT: Kw = 95;
pub const FORWARD: Kw = 96;
pub const FROM: Kw = 97;
pub const FULL: Kw = 98;
pub const FUNCTION: Kw = 99;
pub const FUNCTIONS: Kw = 100;
pub const GRACE: Kw = 101;
pub const GRANT: Kw = 102;
pub const GRANTED: Kw = 103;
pub const GRANTS: Kw = 104;
pub const GRAPHVIZ: Kw = 105;
pub const GROUP: Kw = 106;
pub const GROUPING: Kw = 107;
pub const GROUPS: Kw = 108;
pub const HAVING: Kw = 109;
pub const HOUR: Kw = 110;
pub const IF: Kw = 111;
pub const IGNORE: Kw = 112;
pub const IMMEDIATE: Kw = 113;
pub const IN: Kw = 114;
pub const INCLUDING: Kw = 115;
pub const INITIAL: Kw = 116;
pub const INLINE: Kw = 117;
pub const INNER: Kw = 118;
pub const INPUT: Kw = 119;
pub const INSERT: Kw = 120;
pub const INTERSECT: Kw = 121;
pub const INTERVAL: Kw = 122;
pub const INTO: Kw = 123;
pub const INVOKER: Kw = 124;
pub const IO: Kw = 125;
pub const IS: Kw = 126;
pub const ISOLATION: Kw = 127;
pub const ITERATE: Kw = 128;
pub const JOIN: Kw = 129;
pub const JSON: Kw = 130;
pub const JSON_ARRAY: Kw = 131;
pub const JSON_EXISTS: Kw = 132;
pub const JSON_OBJECT: Kw = 133;
pub const JSON_QUERY: Kw = 134;
pub const JSON_SERIALIZE: Kw = 135;
pub const JSON_TABLE: Kw = 136;
pub const JSON_VALUE: Kw = 137;
pub const KEEP: Kw = 138;
pub const KEY: Kw = 139;
pub const KEYS: Kw = 140;
pub const LANGUAGE: Kw = 141;
pub const LAST: Kw = 142;
pub const LATERAL: Kw = 143;
pub const LEADING: Kw = 144;
pub const LEAVE: Kw = 145;
pub const LEFT: Kw = 146;
pub const LEVEL: Kw = 147;
pub const LIKE: Kw = 148;
pub const LIMIT: Kw = 149;
pub const LISTAGG: Kw = 150;
pub const LOCAL: Kw = 151;
pub const LOCALTIME: Kw = 152;
pub const LOCALTIMESTAMP: Kw = 153;
pub const LOGICAL: Kw = 154;
pub const LOOP: Kw = 155;
pub const MAP: Kw = 156;
pub const MATCH: Kw = 157;
pub const MATCHED: Kw = 158;
pub const MATCHES: Kw = 159;
pub const MATCH_RECOGNIZE: Kw = 160;
pub const MATERIALIZED: Kw = 161;
pub const MEASURES: Kw = 162;
pub const MERGE: Kw = 163;
pub const MINUTE: Kw = 164;
pub const MONTH: Kw = 165;
pub const NATURAL: Kw = 166;
pub const NEAREST: Kw = 167;
pub const NESTED: Kw = 168;
pub const NEXT: Kw = 169;
pub const NFC: Kw = 170;
pub const NFD: Kw = 171;
pub const NFKC: Kw = 172;
pub const NFKD: Kw = 173;
pub const NO: Kw = 174;
pub const NONE: Kw = 175;
pub const NORMALIZE: Kw = 176;
pub const NOT: Kw = 177;
pub const NULL: Kw = 178;
pub const NULLIF: Kw = 179;
pub const NULLS: Kw = 180;
pub const OBJECT: Kw = 181;
pub const OF: Kw = 182;
pub const OFFSET: Kw = 183;
pub const OMIT: Kw = 184;
pub const ON: Kw = 185;
pub const ONE: Kw = 186;
pub const ONLY: Kw = 187;
pub const OPTION: Kw = 188;
pub const OR: Kw = 189;
pub const ORDER: Kw = 190;
pub const ORDINALITY: Kw = 191;
pub const OTHERS: Kw = 192;
pub const OUTER: Kw = 193;
pub const OUTPUT: Kw = 194;
pub const OVER: Kw = 195;
pub const OVERFLOW: Kw = 196;
pub const OVERLAPS: Kw = 197;
pub const OVERLAY: Kw = 198;
pub const PARTIAL: Kw = 199;
pub const PARTITION: Kw = 200;
pub const PARTITIONS: Kw = 201;
pub const PASSING: Kw = 202;
pub const PAST: Kw = 203;
pub const PATH: Kw = 204;
pub const PATTERN: Kw = 205;
pub const PER: Kw = 206;
pub const PERIOD: Kw = 207;
pub const PERMUTE: Kw = 208;
pub const PIVOT: Kw = 209;
pub const PLACING: Kw = 210;
pub const PLAN: Kw = 211;
pub const POSITION: Kw = 212;
pub const PRECEDING: Kw = 213;
pub const PRECISION: Kw = 214;
pub const PREPARE: Kw = 215;
pub const PRIVILEGES: Kw = 216;
pub const PROPERTIES: Kw = 217;
pub const PRUNE: Kw = 218;
pub const QUOTES: Kw = 219;
pub const RANGE: Kw = 220;
pub const READ: Kw = 221;
pub const RECURSIVE: Kw = 222;
pub const REFRESH: Kw = 223;
pub const RENAME: Kw = 224;
pub const REPEAT: Kw = 225;
pub const REPEATABLE: Kw = 226;
pub const REPLACE: Kw = 227;
pub const RESET: Kw = 228;
pub const RESPECT: Kw = 229;
pub const RESTRICT: Kw = 230;
pub const RETURN: Kw = 231;
pub const RETURNING: Kw = 232;
pub const RETURNS: Kw = 233;
pub const REVOKE: Kw = 234;
pub const RIGHT: Kw = 235;
pub const ROLE: Kw = 236;
pub const ROLES: Kw = 237;
pub const ROLLBACK: Kw = 238;
pub const ROLLUP: Kw = 239;
pub const ROW: Kw = 240;
pub const ROWS: Kw = 241;
pub const RUNNING: Kw = 242;
pub const SCALAR: Kw = 243;
pub const SCHEMA: Kw = 244;
pub const SCHEMAS: Kw = 245;
pub const SECOND: Kw = 246;
pub const SECURITY: Kw = 247;
pub const SEEK: Kw = 248;
pub const SELECT: Kw = 249;
pub const SERIALIZABLE: Kw = 250;
pub const SESSION: Kw = 251;
pub const SET: Kw = 252;
pub const SETS: Kw = 253;
pub const SHOW: Kw = 254;
pub const SIMPLE: Kw = 255;
pub const SKIP: Kw = 256;
pub const SOME: Kw = 257;
pub const STALE: Kw = 258;
pub const START: Kw = 259;
pub const STATS: Kw = 260;
pub const SUBSET: Kw = 261;
pub const SUBSTRING: Kw = 262;
pub const SYMMETRIC: Kw = 263;
pub const SYSTEM: Kw = 264;
pub const TABLE: Kw = 265;
pub const TABLES: Kw = 266;
pub const TABLESAMPLE: Kw = 267;
pub const TEXT: Kw = 268;
pub const TEXT_STRING: Kw = 269;
pub const THEN: Kw = 270;
pub const TIES: Kw = 271;
pub const TIME: Kw = 272;
pub const TIMESTAMP: Kw = 273;
pub const TO: Kw = 274;
pub const TRAILING: Kw = 275;
pub const TRANSACTION: Kw = 276;
pub const TRIM: Kw = 277;
pub const TRUE: Kw = 278;
pub const TRUNCATE: Kw = 279;
pub const TRY_CAST: Kw = 280;
pub const TYPE: Kw = 281;
pub const UESCAPE: Kw = 282;
pub const UNBOUNDED: Kw = 283;
pub const UNCOMMITTED: Kw = 284;
pub const UNCONDITIONAL: Kw = 285;
pub const UNION: Kw = 286;
pub const UNIQUE: Kw = 287;
pub const UNKNOWN: Kw = 288;
pub const UNMATCHED: Kw = 289;
pub const UNNEST: Kw = 290;
pub const UNTIL: Kw = 291;
pub const UPDATE: Kw = 292;
pub const USE: Kw = 293;
pub const USER: Kw = 294;
pub const USING: Kw = 295;
pub const UTF16: Kw = 296;
pub const UTF32: Kw = 297;
pub const UTF8: Kw = 298;
pub const VALIDATE: Kw = 299;
pub const VALUE: Kw = 300;
pub const VALUES: Kw = 301;
pub const VERBOSE: Kw = 302;
pub const VERSION: Kw = 303;
pub const VIEW: Kw = 304;
pub const WHEN: Kw = 305;
pub const WHERE: Kw = 306;
pub const WHILE: Kw = 307;
pub const WINDOW: Kw = 308;
pub const WITH: Kw = 309;
pub const WITHIN: Kw = 310;
pub const WITHOUT: Kw = 311;
pub const WORK: Kw = 312;
pub const WRAPPER: Kw = 313;
pub const WRITE: Kw = 314;
pub const YEAR: Kw = 315;
pub const ZONE: Kw = 316;

/// (text, reserved), sorted by text because `lookup` uses binary search.
pub static KEYWORDS: [(&str, bool); 316] = [
    ("ABSENT", false),
    ("ADD", false),
    ("ADMIN", false),
    ("AFTER", false),
    ("ALL", false),
    ("ALTER", true),
    ("ANALYZE", false),
    ("AND", true),
    ("ANY", false),
    ("ARRAY", false),
    ("AS", true),
    ("ASC", false),
    ("ASYMMETRIC", false),
    ("AT", false),
    ("AUTHORIZATION", false),
    ("AUTO", true),
    ("BEGIN", false),
    ("BERNOULLI", false),
    ("BETWEEN", true),
    ("BOTH", false),
    ("BRANCH", false),
    ("BRANCHES", false),
    ("BY", true),
    ("CALL", false),
    ("CALLED", false),
    ("CASCADE", false),
    ("CASE", true),
    ("CAST", true),
    ("CATALOG", false),
    ("CATALOGS", false),
    ("COLUMN", false),
    ("COLUMNS", false),
    ("COMMENT", false),
    ("COMMIT", false),
    ("COMMITTED", false),
    ("CONDITIONAL", false),
    ("CONSTRAINT", true),
    ("COPARTITION", false),
    ("CORRESPONDING", false),
    ("COUNT", false),
    ("CREATE", true),
    ("CROSS", true),
    ("CUBE", true),
    ("CURRENT", false),
    ("CURRENT_CATALOG", true),
    ("CURRENT_DATE", true),
    ("CURRENT_PATH", true),
    ("CURRENT_ROLE", true),
    ("CURRENT_SCHEMA", true),
    ("CURRENT_TIME", true),
    ("CURRENT_TIMESTAMP", true),
    ("CURRENT_USER", true),
    ("DATA", false),
    ("DATE", false),
    ("DAY", false),
    ("DEALLOCATE", true),
    ("DECLARE", false),
    ("DEFAULT", false),
    ("DEFINE", false),
    ("DEFINER", false),
    ("DELETE", true),
    ("DENY", false),
    ("DESC", false),
    ("DESCRIBE", true),
    ("DESCRIPTOR", false),
    ("DETERMINISTIC", false),
    ("DISTINCT", true),
    ("DISTRIBUTED", false),
    ("DO", false),
    ("DOUBLE", false),
    ("DROP", true),
    ("ELSE", true),
    ("ELSEIF", false),
    ("EMPTY", false),
    ("ENCODING", false),
    ("END", true),
    ("ERROR", false),
    ("ESCAPE", true),
    ("EXCEPT", true),
    ("EXCLUDE", false),
    ("EXCLUDING", false),
    ("EXECUTE", false),
    ("EXISTS", true),
    ("EXPLAIN", false),
    ("EXTRACT", true),
    ("FAIL", false),
    ("FALSE", true),
    ("FAST", false),
    ("FETCH", false),
    ("FILTER", false),
    ("FINAL", false),
    ("FIRST", false),
    ("FOLLOWING", false),
    ("FOR", true),
    ("FORMAT", false),
    ("FORWARD", false),
    ("FROM", true),
    ("FULL", true),
    ("FUNCTION", false),
    ("FUNCTIONS", false),
    ("GRACE", false),
    ("GRANT", false),
    ("GRANTED", false),
    ("GRANTS", false),
    ("GRAPHVIZ", false),
    ("GROUP", true),
    ("GROUPING", true),
    ("GROUPS", false),
    ("HAVING", true),
    ("HOUR", false),
    ("IF", false),
    ("IGNORE", false),
    ("IMMEDIATE", false),
    ("IN", true),
    ("INCLUDING", false),
    ("INITIAL", false),
    ("INLINE", false),
    ("INNER", true),
    ("INPUT", false),
    ("INSERT", true),
    ("INTERSECT", true),
    ("INTERVAL", false),
    ("INTO", true),
    ("INVOKER", false),
    ("IO", false),
    ("IS", true),
    ("ISOLATION", false),
    ("ITERATE", false),
    ("JOIN", true),
    ("JSON", false),
    ("JSON_ARRAY", true),
    ("JSON_EXISTS", true),
    ("JSON_OBJECT", true),
    ("JSON_QUERY", true),
    ("JSON_SERIALIZE", true),
    ("JSON_TABLE", true),
    ("JSON_VALUE", true),
    ("KEEP", false),
    ("KEY", false),
    ("KEYS", false),
    ("LANGUAGE", false),
    ("LAST", false),
    ("LATERAL", false),
    ("LEADING", false),
    ("LEAVE", false),
    ("LEFT", true),
    ("LEVEL", false),
    ("LIKE", true),
    ("LIMIT", false),
    ("LISTAGG", true),
    ("LOCAL", false),
    ("LOCALTIME", true),
    ("LOCALTIMESTAMP", true),
    ("LOGICAL", false),
    ("LOOP", false),
    ("MAP", false),
    ("MATCH", false),
    ("MATCHED", false),
    ("MATCHES", false),
    ("MATCH_RECOGNIZE", false),
    ("MATERIALIZED", false),
    ("MEASURES", false),
    ("MERGE", false),
    ("MINUTE", false),
    ("MONTH", false),
    ("NATURAL", true),
    ("NEAREST", false),
    ("NESTED", false),
    ("NEXT", false),
    ("NFC", false),
    ("NFD", false),
    ("NFKC", false),
    ("NFKD", false),
    ("NO", false),
    ("NONE", false),
    ("NORMALIZE", true),
    ("NOT", true),
    ("NULL", true),
    ("NULLIF", false),
    ("NULLS", false),
    ("OBJECT", false),
    ("OF", false),
    ("OFFSET", false),
    ("OMIT", false),
    ("ON", true),
    ("ONE", false),
    ("ONLY", false),
    ("OPTION", false),
    ("OR", true),
    ("ORDER", true),
    ("ORDINALITY", false),
    ("OTHERS", false),
    ("OUTER", true),
    ("OUTPUT", false),
    ("OVER", false),
    ("OVERFLOW", false),
    ("OVERLAPS", true),
    ("OVERLAY", false),
    ("PARTIAL", false),
    ("PARTITION", false),
    ("PARTITIONS", false),
    ("PASSING", false),
    ("PAST", false),
    ("PATH", false),
    ("PATTERN", false),
    ("PER", false),
    ("PERIOD", false),
    ("PERMUTE", false),
    ("PIVOT", false),
    ("PLACING", false),
    ("PLAN", false),
    ("POSITION", false),
    ("PRECEDING", false),
    ("PRECISION", false),
    ("PREPARE", true),
    ("PRIVILEGES", false),
    ("PROPERTIES", false),
    ("PRUNE", false),
    ("QUOTES", false),
    ("RANGE", false),
    ("READ", false),
    ("RECURSIVE", true),
    ("REFRESH", false),
    ("RENAME", false),
    ("REPEAT", false),
    ("REPEATABLE", false),
    ("REPLACE", false),
    ("RESET", false),
    ("RESPECT", false),
    ("RESTRICT", false),
    ("RETURN", false),
    ("RETURNING", false),
    ("RETURNS", false),
    ("REVOKE", false),
    ("RIGHT", true),
    ("ROLE", false),
    ("ROLES", false),
    ("ROLLBACK", false),
    ("ROLLUP", true),
    ("ROW", false),
    ("ROWS", false),
    ("RUNNING", false),
    ("SCALAR", false),
    ("SCHEMA", false),
    ("SCHEMAS", false),
    ("SECOND", false),
    ("SECURITY", false),
    ("SEEK", false),
    ("SELECT", true),
    ("SERIALIZABLE", false),
    ("SESSION", false),
    ("SET", false),
    ("SETS", false),
    ("SHOW", false),
    ("SIMPLE", false),
    ("SKIP", false),
    ("SOME", false),
    ("STALE", false),
    ("START", false),
    ("STATS", false),
    ("SUBSET", false),
    ("SUBSTRING", false),
    ("SYMMETRIC", false),
    ("SYSTEM", false),
    ("TABLE", true),
    ("TABLES", false),
    ("TABLESAMPLE", false),
    ("TEXT", false),
    ("TEXT_STRING", false),
    ("THEN", true),
    ("TIES", false),
    ("TIME", false),
    ("TIMESTAMP", false),
    ("TO", false),
    ("TRAILING", false),
    ("TRANSACTION", false),
    ("TRIM", true),
    ("TRUE", true),
    ("TRUNCATE", false),
    ("TRY_CAST", false),
    ("TYPE", false),
    ("UESCAPE", true),
    ("UNBOUNDED", false),
    ("UNCOMMITTED", false),
    ("UNCONDITIONAL", false),
    ("UNION", true),
    ("UNIQUE", false),
    ("UNKNOWN", false),
    ("UNMATCHED", false),
    ("UNNEST", true),
    ("UNTIL", false),
    ("UPDATE", false),
    ("USE", false),
    ("USER", false),
    ("USING", true),
    ("UTF16", false),
    ("UTF32", false),
    ("UTF8", false),
    ("VALIDATE", false),
    ("VALUE", false),
    ("VALUES", true),
    ("VERBOSE", false),
    ("VERSION", false),
    ("VIEW", false),
    ("WHEN", true),
    ("WHERE", true),
    ("WHILE", false),
    ("WINDOW", false),
    ("WITH", true),
    ("WITHIN", false),
    ("WITHOUT", false),
    ("WORK", false),
    ("WRAPPER", false),
    ("WRITE", false),
    ("YEAR", false),
    ("ZONE", false),
];

const MAX_LEN: usize = 17;

pub fn lookup(word: &[u8]) -> Kw {
    if word.len() < 2 || word.len() > MAX_LEN {
        return NO_KW;
    }
    let mut buf = [0u8; MAX_LEN];
    for (d, s) in buf.iter_mut().zip(word) {
        *d = s.to_ascii_uppercase();
    }
    let key = &buf[..word.len()];
    match KEYWORDS.binary_search_by(|(k, _)| k.as_bytes().cmp(key)) {
        Ok(i) => (i + 1) as Kw,
        Err(_) => NO_KW,
    }
}

pub fn is_reserved(kw: Kw) -> bool {
    kw != NO_KW && KEYWORDS[kw as usize - 1].1
}

pub fn text(kw: Kw) -> &'static str {
    if kw == NO_KW {
        ""
    } else {
        KEYWORDS[kw as usize - 1].0
    }
}

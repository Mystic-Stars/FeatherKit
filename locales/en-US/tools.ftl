# FeatherKit Tool names, descriptions, and per-tool strings (en-US)

# Converters
tool-json-yaml = JSON ↔ YAML
    .desc = Convert between JSON and YAML while preserving key order.
tool-timestamp = Timestamp Converter
    .desc = Convert Unix timestamps and human-readable dates across time zones.
tool-number-base = Number Base Converter
    .desc = Convert arbitrary-precision numbers between BIN, OCT, DEC, and HEX.
tool-cron = Cron Parser
    .desc = Parse cron expressions and preview upcoming execution times.

# Encoders / Decoders
tool-base64-text = Base64 Text
    .desc = Encode and decode UTF-8 text or inspect binary Base64 payloads.
tool-base64-image = Base64 Image
    .desc = Convert image files to Base64 data URIs and preview decoded images.
tool-url = URL Encoder / Decoder
    .desc = Percent-encode or decode URLs and inspect query parameters.
tool-html = HTML Entities
    .desc = Encode or decode HTML special characters and numeric entities.
tool-gzip = GZip Compressor
    .desc = Compress text to Base64 GZip or decompress GZip payloads.
tool-jwt = JWT Debugger
    .desc = Decode, verify HS256/384/512 signatures, and encode JSON Web Tokens.
tool-qr = QR Code Generator
    .desc = Generate crisp QR codes with configurable error correction and PNG export.
tool-escape = String Escape / Unescape
    .desc = Escape or unescape strings for JSON, C/JS, Unicode, and SQL.

# Formatters
tool-json-formatter = JSON Formatter
    .desc = Format, minify, validate, and browse JSON documents as a tree.
tool-sql-formatter = SQL Formatter
    .desc = Format SQL queries with customizable indentation and keyword casing.
tool-xml-formatter = XML Formatter
    .desc = Pretty-print or minify XML documents while preserving comments and CDATA.

# Generators
tool-hash = Hash / Checksum
    .desc = Compute MD5, SHA-1/2/3, CRC32, and HMAC digests for text or files.
tool-uuid = UUID / ULID Generator
    .desc = Generate UUID v4/v7, ULID, or Nil IDs and inspect existing UUIDs.
tool-lorem = Lorem Ipsum
    .desc = Generate Latin or Chinese placeholder words, sentences, and paragraphs.
tool-password = Password Generator
    .desc = Generate cryptographically strong passwords with entropy estimation.

# Graphics
tool-color = Color Converter
    .desc = Pick colors, convert between HEX/RGB/HSL/HSV/CMYK, and check WCAG contrast.

# Testers
tool-regex = Regex Tester
    .desc = Test regular expressions with live highlights, capture groups, and replacement.
tool-json-path = JSONPath Tester
    .desc = Query JSON documents with RFC 9535 JSONPath expressions.

# Text
tool-text-utils = Text Utilities
    .desc = Transform text case, manipulate lines, and view live text statistics.
tool-text-diff = Text Diff
    .desc = Compare two texts with line, word, or character diff highlighting.
tool-list-compare = List Compare
    .desc = Find unique items, intersections, and unions between two line lists.
tool-markdown = Markdown Preview
    .desc = Write Markdown and preview rendered blocks natively.

# Base64 Text
base64-mode = Conversion Mode
base64-url-safe = URL-Safe Alphabet
base64-url-safe-desc = Use '-' and '_' instead of '+' and '/'.
base64-no-pad = Omit Padding
base64-no-pad-desc = Do not append trailing '=' padding characters.
base64-binary-notice = Decoded payload ({ $bytes } bytes) is not valid UTF-8. Showing hexadecimal preview below.

# JSON Formatter
json-sort-keys = Sort Object Keys
json-sort-keys-desc = Recursively sort all object keys alphabetically.
json-view-text = Text
json-view-tree = Tree
json-tree-truncated = Tree view shows the first { $limit } nodes for smooth rendering.
json-tree-empty = Enter valid JSON to browse its tree structure.

# JSON <-> YAML
json-yaml-direction = Conversion Direction
json-yaml-j2y = JSON → YAML
json-yaml-y2j = YAML → JSON
json-yaml-json-indent = JSON Indentation

# URL Encoder / Decoder
url-mode-component = Component (encodeURIComponent)
url-mode-full = Full URL (encodeURI)
url-mode-form = Form (space as '+')
url-parsed-title = Parsed URL Components
url-part = Component
url-value = Value
url-query-params = Query Parameters
url-param-key = Parameter
url-param-value = Value

# HTML Entities
html-scope = Encoding Scope
html-scope-special = Special Characters Only (< > & " ')
html-scope-non-ascii = Special + Non-ASCII (Numeric Entities)

# JWT Debugger
jwt-tab-decode = Decode & Verify
jwt-tab-encode = Encode
jwt-token = JWT Token
jwt-header = Header
jwt-payload = Payload
jwt-claims = Standard Claims
jwt-claim-name = Claim
jwt-claim-value = Value
jwt-claim-info = Interpretation
jwt-expired = Expired
jwt-not-yet-valid = Not yet valid
jwt-active = Active
jwt-verify-section = Signature Verification
jwt-algorithm = Algorithm
jwt-secret = Secret Key
jwt-secret-placeholder = Enter HMAC signing secret…
jwt-secret-base64 = Secret is Base64 encoded
jwt-sig-valid = Signature Verified
jwt-sig-invalid = Invalid Signature
jwt-sig-unverified = Enter secret to verify
jwt-sig-unsupported = Asymmetric algorithms (RS/ES/PS) verification is not supported offline yet.

# Hash / Checksum
hash-tab-text = Text
hash-tab-file = File
hash-algorithms = Algorithms
hash-hmac = HMAC Mode
hash-hmac-desc = Compute keyed HMAC digests using a secret key (CRC32 excluded).
hash-hmac-key = HMAC Secret Key
hash-hmac-key-placeholder = Enter secret key…
hash-pick-file = Choose File
hash-file-selected = { $name } ({ $size })
hash-file-hint = Choose a file or drag and drop one onto this window to hash it.
hash-verify = Verify Expected Digest
hash-verify-placeholder = Paste an expected hash to highlight a matching algorithm…
hash-matched = Matched
hash-no-match = No matching digest

# UUID / ULID
uuid-version = ID Type
uuid-count = Count
uuid-hyphens = Include Hyphens
uuid-braces = Wrap in Braces
uuid-inspect-section = Inspect UUID
uuid-inspect-placeholder = Paste a UUID to inspect its version, variant, and timestamp…
uuid-inspect-version = Version
uuid-inspect-variant = Variant
uuid-inspect-timestamp = Embedded Timestamp (v7)
uuid-inspect-standard = Canonical Form

# Timestamp Converter
ts-unix-input = Unix Timestamp
ts-unix-placeholder = e.g. 1700000000 or 1700000000000
ts-unit = Timestamp Unit
ts-unit-auto = Auto Detect
ts-unit-sec = Seconds (s)
ts-unit-ms = Milliseconds (ms)
ts-unit-us = Microseconds (µs)
ts-unit-ns = Nanoseconds (ns)
ts-date-input = Date / Time String
ts-date-placeholder = e.g. 2026-12-05 14:30:00 or 2026-12-05T14:30:00Z
ts-now = Now
ts-timezone = Target Time Zone
ts-out-local = Local Time
ts-out-selected-tz = Target Zone Time
ts-out-utc-iso = UTC (ISO 8601)
ts-out-rfc3339 = RFC 3339
ts-out-rfc2822 = RFC 2822
ts-out-unix-s = Unix Seconds
ts-out-unix-ms = Unix Milliseconds
ts-out-relative = Relative Time
ts-out-weekday = Day of Week
ts-out-day-of-year = Day of Year
ts-out-iso-week = ISO Week

# Number Base Converter
numbase-input = Number Input
numbase-input-placeholder = e.g. 255, 0xFF, 0b11111111, -42
numbase-input-base = Input Base
numbase-auto = Auto (0x / 0b / 0o / dec)
numbase-bin = Binary (Base 2)
numbase-oct = Octal (Base 8)
numbase-dec = Decimal (Base 10)
numbase-hex = Hexadecimal (Base 16)
numbase-group = Group Digits
numbase-group-desc = Insert spaces every 4 digits (or 3 for decimal) for readability.

# Regex Tester
regex-pattern = Regular Expression
regex-pattern-placeholder = e.g. (?P<user>\w+)@(?P<host>[\w.-]+)
regex-no-lookaround = Powered by Rust regex (linear-time guaranteed; lookaround and backreferences are not supported).
regex-test-text = Test Text
regex-matches-count = { $count } matches
regex-preview = Highlighted Matches
regex-preview-truncated = Preview truncated to first 5,000 characters / 500 matches.
regex-col-index = #
regex-col-match = Match
regex-col-range = Span
regex-col-groups = Capture Groups
regex-replace-section = Replace
regex-replace-placeholder = Supports $1, $2, ${name}…
regex-replace-output = Replaced Output

# Text Utilities
textu-case-group = Case Conversion
textu-line-group = Line Operations
textu-other-group = Other Transforms
textu-stats-group = Statistics
textu-apply-input = Use Output as Input
textu-sort-asc = Sort A → Z
textu-sort-desc = Sort Z → A
textu-sort-natural = Natural Sort
textu-reverse-lines = Reverse Lines
textu-dedup = Deduplicate
textu-remove-empty = Remove Empty
textu-trim-lines = Trim Lines
textu-shuffle = Shuffle
textu-line-numbers = Number Lines
textu-reverse-text = Reverse Text
textu-to-halfwidth = Fullwidth → Halfwidth
textu-to-fullwidth = Halfwidth → Fullwidth
textu-stat-chars = Characters
textu-stat-nonws = Non-whitespace
textu-stat-bytes = UTF-8 Bytes
textu-stat-words = Words
textu-stat-lines = Lines
textu-stat-paragraphs = Paragraphs
textu-stat-cjk = CJK Chars
textu-stat-read-time = Est. Read Time

# GZip
gzip-compress = Compress
gzip-decompress = Decompress
gzip-mode-tip = Compress: Text → Base64 GZip · Decompress: Base64 GZip → Text
gzip-level = Compression Level
gzip-ratio = Ratio: { $ratio }%
gzip-sizes = { $orig } → { $comp }

# String Escape
escape-action-escape = Escape
escape-action-unescape = Unescape
escape-style = Escape Style
escape-style-json = JSON String
escape-style-cjs = C / JavaScript
escape-style-unicode = Unicode (\uXXXX)
escape-style-sql = SQL Single Quotes

# SQL Formatter
sql-uppercase = Uppercase Keywords
sql-uppercase-desc = Convert SQL reserved keywords to UPPERCASE.
sql-lines-between = Blank Lines Between Queries

# Lorem Ipsum
lorem-unit = Unit
lorem-words = Words
lorem-sentences = Sentences
lorem-paragraphs = Paragraphs
lorem-count = Count
lorem-lang = Language
lorem-lang-latin = Latin
lorem-lang-chinese = Chinese
lorem-start-classic = Start with "Lorem ipsum…"

# Password Generator
pwd-length = Length
pwd-count = Count
pwd-chars = Character Sets
pwd-upper = A–Z
pwd-lower = a–z
pwd-digits = 0–9
pwd-symbols = Symbols
pwd-exclude-ambiguous = Exclude Ambiguous
pwd-exclude-ambiguous-desc = Omit visually similar characters (0, O, 1, l, I, |).
pwd-custom-symbols = Symbol Set
pwd-entropy = { $bits } bits entropy
pwd-weak = Weak
pwd-fair = Fair
pwd-good = Good
pwd-strong = Strong
pwd-very-strong = Very Strong

# Color Converter
color-picker-label = Pick Color
color-input-label = Color Input
color-input-placeholder = #4F46E5, rgb(79, 70, 229), hsl(243, 75%, 59%), or CSS name…
color-formats = Color Formats
color-contrast = WCAG Contrast
color-on-white = On White (#FFFFFF)
color-on-black = On Black (#000000)
color-shades = Tints & Shades (click to select)

# Cron Parser
cron-expr = Cron Expression
cron-expr-placeholder = e.g. */15 * * * *
cron-with-seconds = Include Seconds Field (6-part)
cron-count = Upcoming Executions
cron-meaning = Human Summary
cron-next-runs = Next Scheduled Runs
cron-col-index = #
cron-col-time = Local Time
cron-col-relative = Relative
cron-col-weekday = Weekday
cron-field-second = Second
cron-field-minute = Minute
cron-field-hour = Hour
cron-field-dom = Day of Month
cron-field-month = Month
cron-field-dow = Day of Week
cron-token-any = Every value ({ $range })
cron-token-step = Every { $step } step(s) in { $range }
cron-token-stepped = Stepped range: { $value }
cron-token-list = Specific list: { $value }
cron-token-range = Inclusive range: { $value }
cron-token-exact = At { $value } (valid: { $range })
cron-fields = Field Breakdown
cron-col-field = Field
cron-col-expr = Token
cron-col-desc = Meaning
cron-cheatsheet = Syntax Quick Reference
cron-cheatsheet-body = * any value  |  , value list (1,3,5)  |  - range (1-5)  |  / step (*/15)  |  MON-FRI weekdays

# Text Diff
diff-old = Original Text
diff-new = Modified Text
diff-granularity = Granularity
diff-line = Line
diff-word = Word
diff-char = Character
diff-ignore-case = Ignore Case
diff-ignore-ws = Ignore Leading/Trailing Whitespace
diff-identical = Texts are identical.
diff-summary = +{ $added } / −{ $removed }

# List Compare
listcmp-list-a = List A
listcmp-list-b = List B
listcmp-ignore-case = Ignore Case
listcmp-trim = Trim Whitespace
listcmp-dedup = Deduplicate
listcmp-only-a = Only in A ({ $count })
listcmp-only-b = Only in B ({ $count })
listcmp-intersection = Intersection ({ $count })
listcmp-union = Union ({ $count })

# Markdown Preview
md-editor = Markdown Source
md-preview = Native Preview
md-empty = Start typing Markdown to see the live native preview.

# JSONPath
jpath-query = JSONPath Expression (RFC 9535)
jpath-query-placeholder = e.g. $.store.book[*].author
jpath-matches = { $count } matches

# QR Code
qr-content = Content
qr-ec = Error Correction
qr-ec-l = Low (7%)
qr-ec-m = Medium (15%)
qr-ec-q = Quartile (25%)
qr-ec-h = High (30%)
qr-size = Output Size (px)
qr-margin = Quiet Zone (modules)
qr-save-png = Save PNG
qr-empty = Enter text above to generate a QR code.

# Base64 Image
b64img-tab-to-b64 = File → Base64
b64img-tab-to-img = Base64 → Image
b64img-pick-image = Choose Image File
b64img-data-uri = Include Data URI Prefix
b64img-data-uri-desc = Prepend data:image/...;base64, header.
b64img-drop-hint = Choose an image file or drag and drop one onto the window.
b64img-no-preview = Preview supports PNG and JPEG. You can still inspect metadata and save the decoded file.
b64img-save-image = Save Image

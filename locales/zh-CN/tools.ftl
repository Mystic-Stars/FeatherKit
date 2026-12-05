# FeatherKit 工具名称、描述及工具内部文案（zh-CN）

# 转换器
tool-json-yaml = JSON ↔ YAML
    .desc = 在 JSON 与 YAML 之间互相转换并保持键顺序。
tool-timestamp = 时间戳转换
    .desc = 双向转换 Unix 时间戳与可读日期，支持多时区。
tool-number-base = 进制转换
    .desc = 支持任意精度与负数的二、八、十、十六进制互转。
tool-cron = Cron 解析
    .desc = 解析 Cron 表达式并预览未来多次触发时间。

# 编码 / 解码
tool-base64-text = Base64 文本
    .desc = 编解码 UTF-8 文本，支持 URL-Safe 与二进制十六进制预览。
tool-base64-image = Base64 图片
    .desc = 图片文件与 Base64 互转，支持 PNG/JPEG 原生预览与保存。
tool-url = URL 编解码
    .desc = 对 URL 组件、完整链接或表单进行百分号编解码并解析参数。
tool-html = HTML 实体
    .desc = 编解码 HTML 特殊字符与非 ASCII 数字实体。
tool-gzip = GZip 压缩
    .desc = 将文本 GZip 压缩为 Base64 或解压 GZip 数据并展示压缩率。
tool-jwt = JWT 调试器
    .desc = 解析 JWT 声明、校验 HS256/384/512 签名并生成新 Token。
tool-qr = 二维码生成
    .desc = 生成可配置纠错等级与尺寸的二维码并导出 PNG。
tool-escape = 字符串转义
    .desc = 支持 JSON、C/JS、Unicode 与 SQL 风格的字符串转义与反转义。

# 格式化
tool-json-formatter = JSON 格式化
    .desc = 格式化、压缩、校验 JSON，并提供原生树视图浏览。
tool-sql-formatter = SQL 格式化
    .desc = 美化 SQL 查询，支持自定义缩进与关键字大小写。
tool-xml-formatter = XML 格式化
    .desc = 美化或压缩 XML 文档，保留注释与 CDATA。

# 生成器
tool-hash = 哈希 / 校验和
    .desc = 计算文本或文件的 MD5、SHA-1/2/3、CRC32 与 HMAC，支持校验比对。
tool-uuid = UUID / ULID 生成
    .desc = 批量生成 UUID v4/v7、ULID 或 Nil，并解析已有 UUID 信息。
tool-lorem = Lorem Ipsum 假文
    .desc = 生成拉丁文或中文占位词、句子与段落。
tool-password = 密码生成
    .desc = 使用密码学安全随机数生成强密码并评估熵强度。

# 图形
tool-color = 颜色转换
    .desc = 拾色并互转 HEX/RGB/HSL/HSV/CMYK，检查 WCAG 对比度与色阶。

# 测试器
tool-regex = 正则测试
    .desc = 实时测试正则表达式，查看高亮预览、捕获分组与替换结果。
tool-json-path = JSONPath 测试
    .desc = 使用 RFC 9535 JSONPath 表达式查询 JSON 数据。

# 文本
tool-text-utils = 文本工具
    .desc = 转换命名大小写、排序去重等行处理，并统计字数与阅读时长。
tool-text-diff = 文本对比
    .desc = 对比两段文本的行、词或字符级差异并高亮变更。
tool-list-compare = 列表比较
    .desc = 计算两个列表的差集、交集与并集。
tool-markdown = Markdown 预览
    .desc = 编辑 Markdown 并使用原生组件实时渲染预览。

# Base64 文本
base64-mode = 转换模式
base64-url-safe = URL 安全字符表
base64-url-safe-desc = 使用 '-' 和 '_' 替代 '+' 和 '/'。
base64-no-pad = 省略填充符
base64-no-pad-desc = 不在末尾附加 '=' 填充字符。
base64-binary-notice = 解码结果（{ $bytes } 字节）不是有效 UTF-8 文本，以下展示十六进制预览。

# JSON 格式化
json-sort-keys = 按键名排序
json-sort-keys-desc = 递归按字母顺序排列所有 JSON 对象的键。
json-view-text = 文本
json-view-tree = 树视图
json-tree-truncated = 为保证流畅渲染，树视图仅展示前 { $limit } 个节点。
json-tree-empty = 输入有效 JSON 即可浏览其树形结构。

# JSON <-> YAML
json-yaml-direction = 转换方向
json-yaml-j2y = JSON → YAML
json-yaml-y2j = YAML → JSON
json-yaml-json-indent = JSON 缩进

# URL 编解码
url-mode-component = 组件（encodeURIComponent）
url-mode-full = 完整 URL（encodeURI）
url-mode-form = 表单（空格转为 '+'）
url-parsed-title = URL 结构解析
url-part = 部分
url-value = 值
url-query-params = 查询参数
url-param-key = 参数名
url-param-value = 参数值

# HTML 实体
html-scope = 编码范围
html-scope-special = 仅特殊字符（< > & " '）
html-scope-non-ascii = 特殊字符 + 全部非 ASCII（数字实体）

# JWT 调试器
jwt-tab-decode = 解码与验签
jwt-tab-encode = 编码生成
jwt-token = JWT 令牌
jwt-header = Header 头部
jwt-payload = Payload 载荷
jwt-claims = 标准声明
jwt-claim-name = 声明
jwt-claim-value = 原始值
jwt-claim-info = 说明
jwt-expired = 已过期
jwt-not-yet-valid = 尚未生效
jwt-active = 有效期内
jwt-verify-section = 签名校验
jwt-algorithm = 签名算法
jwt-secret = 密钥
jwt-secret-placeholder = 输入 HMAC 签名密钥…
jwt-secret-base64 = 密钥为 Base64 编码
jwt-sig-valid = 签名有效
jwt-sig-invalid = 签名无效
jwt-sig-unverified = 输入密钥以校验签名
jwt-sig-unsupported = 暂不支持非对称算法（RS/ES/PS）的离线验签。

# 哈希 / 校验和
hash-tab-text = 文本
hash-tab-file = 文件
hash-algorithms = 算法选择
hash-hmac = HMAC 模式
hash-hmac-desc = 使用密钥计算带密钥的 HMAC 摘要（不含 CRC32）。
hash-hmac-key = HMAC 密钥
hash-hmac-key-placeholder = 输入密钥…
hash-pick-file = 选择文件
hash-file-selected = { $name }（{ $size }）
hash-file-hint = 点击选择文件，或直接将文件拖入窗口以计算哈希。
hash-verify = 校验期望值
hash-verify-placeholder = 粘贴期望的哈希值，匹配的行将高亮显示…
hash-matched = 匹配成功
hash-no-match = 未匹配到相同摘要

# UUID / ULID
uuid-version = ID 类型
uuid-count = 生成数量
uuid-hyphens = 包含连字符
uuid-braces = 添加花括号
uuid-inspect-section = 解析 UUID
uuid-inspect-placeholder = 粘贴 UUID 以查看版本、变体与时间戳…
uuid-inspect-version = 版本
uuid-inspect-variant = 变体
uuid-inspect-timestamp = 内嵌时间（v7）
uuid-inspect-standard = 标准格式

# 时间戳转换
ts-unix-input = Unix 时间戳
ts-unix-placeholder = 如 1700000000 或 1700000000000
ts-unit = 时间戳单位
ts-unit-auto = 自动识别
ts-unit-sec = 秒 (s)
ts-unit-ms = 毫秒 (ms)
ts-unit-us = 微秒 (µs)
ts-unit-ns = 纳秒 (ns)
ts-date-input = 日期时间字符串
ts-date-placeholder = 如 2026-12-05 14:30:00 或 2026-12-05T14:30:00Z
ts-now = 当前时间
ts-timezone = 目标时区
ts-out-local = 本地时间
ts-out-selected-tz = 目标时区时间
ts-out-utc-iso = UTC (ISO 8601)
ts-out-rfc3339 = RFC 3339
ts-out-rfc2822 = RFC 2822
ts-out-unix-s = Unix 秒
ts-out-unix-ms = Unix 毫秒
ts-out-relative = 相对时间
ts-out-weekday = 星期
ts-out-day-of-year = 年内第几天
ts-out-iso-week = ISO 周数

# 进制转换
numbase-input = 数值输入
numbase-input-placeholder = 如 255、0xFF、0b11111111、-42
numbase-input-base = 输入进制
numbase-auto = 自动识别（0x / 0b / 0o / 十进制）
numbase-bin = 二进制 (BIN)
numbase-oct = 八进制 (OCT)
numbase-dec = 十进制 (DEC)
numbase-hex = 十六进制 (HEX)
numbase-group = 分组显示
numbase-group-desc = 每 4 位（十进制每 3 位）插入空格以便阅读。

# 正则测试
regex-pattern = 正则表达式
regex-pattern-placeholder = 如 (?P<user>\w+)@(?P<host>[\w.-]+)
regex-no-lookaround = 基于 Rust regex 引擎（线性时间防回溯；暂不支持环视断言与反向引用）。
regex-test-text = 测试文本
regex-matches-count = 共 { $count } 处匹配
regex-preview = 匹配高亮预览
regex-preview-truncated = 预览已截断至前 5,000 字符 / 500 处匹配。
regex-col-index = 序号
regex-col-match = 匹配文本
regex-col-range = 起止位置
regex-col-groups = 捕获分组
regex-replace-section = 替换
regex-replace-placeholder = 支持 $1、$2、${name}…
regex-replace-output = 替换结果

# 文本工具
textu-case-group = 大小写与命名转换
textu-line-group = 行处理
textu-other-group = 其他变换
textu-stats-group = 文本统计
textu-apply-input = 将输出填回输入
textu-sort-asc = 升序 A → Z
textu-sort-desc = 降序 Z → A
textu-sort-natural = 自然排序
textu-reverse-lines = 反转行序
textu-dedup = 去除重复行
textu-remove-empty = 移除空行
textu-trim-lines = 去除行首尾空白
textu-shuffle = 随机打乱
textu-line-numbers = 添加行号
textu-reverse-text = 反转字符
textu-to-halfwidth = 全角 → 半角
textu-to-fullwidth = 半角 → 全角
textu-stat-chars = 字符数
textu-stat-nonws = 非空白字符
textu-stat-bytes = UTF-8 字节
textu-stat-words = 单词数
textu-stat-lines = 行数
textu-stat-paragraphs = 段落数
textu-stat-cjk = 中文字符
textu-stat-read-time = 预计阅读时长

# GZip 压缩
gzip-compress = 压缩
gzip-decompress = 解压
gzip-mode-tip = 压缩：文本 → Base64 GZip；解压：Base64 GZip → 文本
gzip-level = 压缩级别
gzip-ratio = 压缩率：{ $ratio }%
gzip-sizes = { $orig } → { $comp }

# 字符串转义
escape-action-escape = 转义
escape-action-unescape = 反转义
escape-style = 转义风格
escape-style-json = JSON 字符串
escape-style-cjs = C / JavaScript
escape-style-unicode = Unicode（\uXXXX）
escape-style-sql = SQL 单引号

# SQL 格式化
sql-uppercase = 关键字大写
sql-uppercase-desc = 将 SQL 保留关键字转为全大写。
sql-lines-between = 查询间空行数

# Lorem Ipsum 假文
lorem-unit = 生成单位
lorem-words = 单词 / 词组
lorem-sentences = 句子
lorem-paragraphs = 段落
lorem-count = 数量
lorem-lang = 语言
lorem-lang-latin = 拉丁文
lorem-lang-chinese = 中文假文
lorem-start-classic = 以 "Lorem ipsum…" 开头

# 密码生成
pwd-length = 密码长度
pwd-count = 生成数量
pwd-chars = 字符集
pwd-upper = A–Z
pwd-lower = a–z
pwd-digits = 0–9
pwd-symbols = 符号
pwd-exclude-ambiguous = 排除易混淆字符
pwd-exclude-ambiguous-desc = 移除外观相似字符（0, O, 1, l, I, |）。
pwd-custom-symbols = 自定义符号集
pwd-entropy = 熵值 { $bits } bits
pwd-weak = 弱
pwd-fair = 一般
pwd-good = 良好
pwd-strong = 强
pwd-very-strong = 极强

# 颜色转换
color-picker-label = 拾色器
color-input-label = 颜色值输入
color-input-placeholder = #4F46E5、rgb(79, 70, 229)、hsl(243, 75%, 59%) 或 CSS 颜色名…
color-formats = 颜色格式
color-contrast = WCAG 对比度
color-on-white = 白色背景 (#FFFFFF)
color-on-black = 黑色背景 (#000000)
color-shades = 明暗色阶（点击选用）

# Cron 解析
cron-expr = Cron 表达式
cron-expr-placeholder = 如 */15 * * * *
cron-with-seconds = 包含秒字段（6 段式）
cron-count = 展示触发次数
cron-meaning = 自然语言说明
cron-next-runs = 未来触发时间
cron-col-index = 序号
cron-col-time = 本地时间
cron-col-relative = 相对时间
cron-col-weekday = 星期
cron-field-second = 秒
cron-field-minute = 分钟
cron-field-hour = 小时
cron-field-dom = 日
cron-field-month = 月
cron-field-dow = 星期
cron-token-any = 任意值（{ $range }）
cron-token-step = 在 { $range } 内每隔 { $step }
cron-token-stepped = 带步长的范围：{ $value }
cron-token-list = 指定列表：{ $value }
cron-token-range = 范围（含两端）：{ $value }
cron-token-exact = 固定为 { $value }（可选 { $range }）
cron-fields = 字段解析
cron-col-field = 字段
cron-col-expr = 原值
cron-col-desc = 含义
cron-cheatsheet = 语法速查
cron-cheatsheet-body = * 任意值  |  , 枚举列表 (1,3,5)  |  - 范围 (1-5)  |  / 步长 (*/15)  |  MON-FRI 工作日

# 文本对比
diff-old = 原文
diff-new = 新文
diff-granularity = 对比粒度
diff-line = 按行
diff-word = 按词
diff-char = 按字符
diff-ignore-case = 忽略大小写
diff-ignore-ws = 忽略行首尾空白
diff-identical = 两段文本完全一致。
diff-summary = +{ $added } / −{ $removed }

# 列表比较
listcmp-list-a = 列表 A
listcmp-list-b = 列表 B
listcmp-ignore-case = 忽略大小写
listcmp-trim = 去除首尾空白
listcmp-dedup = 去除重复项
listcmp-only-a = 仅 A ({ $count })
listcmp-only-b = 仅 B ({ $count })
listcmp-intersection = 交集 ({ $count })
listcmp-union = 并集 ({ $count })

# Markdown 预览
md-editor = Markdown 源码
md-preview = 原生预览
md-empty = 在左侧输入 Markdown 即可查看实时原生渲染预览。

# JSONPath 测试
jpath-query = JSONPath 表达式（RFC 9535）
jpath-query-placeholder = 如 $.store.book[*].author
jpath-matches = 共匹配 { $count } 项

# 二维码生成
qr-content = 编码内容
qr-ec = 纠错等级
qr-ec-l = 低 (L · 7%)
qr-ec-m = 中 (M · 15%)
qr-ec-q = 较高 (Q · 25%)
qr-ec-h = 高 (H · 30%)
qr-size = 输出尺寸 (px)
qr-margin = 静区边距 (模块数)
qr-save-png = 保存 PNG
qr-empty = 在上方输入文本以生成二维码预览。

# Base64 图片
b64img-tab-to-b64 = 文件 → Base64
b64img-tab-to-img = Base64 → 图片
b64img-pick-image = 选择图片文件
b64img-data-uri = 包含 Data URI 前缀
b64img-data-uri-desc = 在头部附加 data:image/...;base64,。
b64img-drop-hint = 点击选择图片文件，或直接将图片拖入窗口。
b64img-no-preview = 原生预览支持 PNG 与 JPEG，其他格式可查看元信息并保存为文件。
b64img-save-image = 保存图片

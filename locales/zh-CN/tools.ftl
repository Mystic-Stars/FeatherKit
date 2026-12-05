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

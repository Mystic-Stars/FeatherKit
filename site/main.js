(() => {
  const REPO = "Mystic-Stars/FeatherKit";
  const REPO_URL = `https://github.com/${REPO}`;
  const LINKS = {
    download: `${REPO_URL}/releases/latest`,
    portable: `${REPO_URL}/releases/latest`,
    installer: `${REPO_URL}/releases/latest`,
    releases: `${REPO_URL}/releases`,
    source: REPO_URL,
    changelog: `${REPO_URL}/blob/master/CHANGELOG.md`,
    issues: `${REPO_URL}/issues`,
    notices: `${REPO_URL}/blob/master/THIRD-PARTY-NOTICES.md`,
    license: `${REPO_URL}/blob/master/LICENSE`,
  };

  const CATEGORIES = {
    convert: {
      lead: "在常见数据格式与表示之间来回转换，键顺序、精度和时区都不丢。",
      tools: [
        ["JSON ↔ YAML", "在 JSON 与 YAML 之间互相转换并保持键顺序。"],
        ["时间戳转换", "双向转换 Unix 时间戳与可读日期，支持多时区。"],
        ["进制转换", "支持任意精度与负数的二、八、十、十六进制互转。"],
        ["Cron 解析", "解析 Cron 表达式并预览未来多次触发时间。"],
      ],
    },
    encode: {
      lead: "Base64、URL、JWT、GZip……编码解码一次就绪，结果可一键发送到下一个工具。",
      tools: [
        ["Base64 文本", "编解码 UTF-8 文本，支持 URL-Safe 与十六进制预览。"],
        ["Base64 图片", "图片与 Base64 互转，PNG/JPEG 原生预览与保存。"],
        ["URL 编解码", "百分号编解码 URL 组件、链接或表单并解析参数。"],
        ["HTML 实体", "编解码 HTML 特殊字符与非 ASCII 数字实体。"],
        ["GZip 压缩", "压缩为 Base64 或解压 GZip 数据并展示压缩率。"],
        ["JWT 调试器", "解析声明、校验 HS256/384/512 签名并生成 Token。"],
        ["二维码生成", "可配置纠错等级与尺寸，导出 PNG。"],
        ["字符串转义", "JSON、C/JS、Unicode 与 SQL 风格的转义与反转义。"],
      ],
    },
    format: {
      lead: "把压成一行的数据还原成看得懂的结构，也能反过来压缩。",
      tools: [
        ["JSON 格式化", "格式化、压缩、校验 JSON，并提供原生树视图浏览。"],
        ["SQL 格式化", "美化 SQL 查询，支持自定义缩进与关键字大小写。"],
        ["XML 格式化", "美化或压缩 XML 文档，保留注释与 CDATA。"],
      ],
    },
    generate: {
      lead: "哈希、UUID、假文与强密码，全部在本机用安全的随机数生成。",
      tools: [
        ["哈希 / 校验和", "MD5、SHA-1/2/3、CRC32 与 HMAC，大文件后台流式计算。"],
        ["UUID / ULID", "批量生成 UUID v4/v7、ULID 或 Nil，并解析已有 UUID。"],
        ["Lorem Ipsum", "生成拉丁文或中文占位词、句子与段落。"],
        ["密码生成", "密码学安全随机数生成强密码并评估熵强度。"],
      ],
    },
    graphic: {
      lead: "拾色、换算色彩空间、检查对比度，一个面板里完成。",
      tools: [["颜色转换", "HEX/RGB/HSL/HSV/CMYK 互转，WCAG 对比度与 10 阶色板。"]],
    },
    test: {
      lead: "边写边看结果：高亮匹配、捕获分组和查询命中实时更新。",
      tools: [
        ["正则测试", "实时高亮、捕获分组表与模板替换结果。"],
        ["JSONPath 测试", "使用 RFC 9535 JSONPath 表达式查询 JSON 数据。"],
      ],
    },
    text: {
      lead: "大小写、排序去重、差异对比与 Markdown 预览，处理文本不用再开编辑器。",
      tools: [
        ["文本工具", "10 种大小写、行处理、全半角与实时字数统计。"],
        ["文本对比", "行、词或字符级差异高亮。"],
        ["列表比较", "计算两个列表的差集、交集与并集。"],
        ["Markdown 预览", "编辑 Markdown 并用原生组件实时渲染。"],
      ],
    },
  };

  const $ = (s, root = document) => root.querySelector(s);
  const $$ = (s, root = document) => Array.from(root.querySelectorAll(s));
  const nav = $("[data-nav]");
  const privacy = $(".privacy");
  const reduceMotion = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const hasGsap = typeof window.gsap !== "undefined" && typeof window.ScrollTrigger !== "undefined";

  for (const el of $$("[data-link]")) {
    const url = LINKS[el.dataset.link];
    if (url) {
      el.href = url;
      el.target = "_blank";
      el.rel = "noopener noreferrer";
    }
  }

  function formatSize(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return "";
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`;
    return `${bytes} B`;
  }

  async function hydrateLatestRelease() {
    if (typeof fetch !== "function") return;
    const controller = typeof AbortController !== "undefined" ? new AbortController() : null;
    const timer = controller ? setTimeout(() => controller.abort(), 5000) : null;
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
        signal: controller?.signal,
      });
      if (!res.ok) return;
      const release = await res.json();
      if (!release || release.draft || !release.tag_name) return;

      for (const el of $$("[data-release-version]")) {
        el.textContent = release.tag_name;
      }

      if (release.html_url) {
        for (const el of $$('[data-link="download"]')) {
          el.href = release.html_url;
        }
      }

      const assets = Array.isArray(release.assets) ? release.assets : [];
      const portable = assets.find((a) => /portable.*\.exe$/i.test(a.name || ""));
      const installer = assets.find((a) => /(setup|installer).*\.exe$/i.test(a.name || ""));

      if (portable?.browser_download_url) {
        for (const el of $$('[data-link="portable"]')) {
          el.href = portable.browser_download_url;
          if (el.hasAttribute("data-show-size") && portable.size) {
            el.textContent = `下载单文件版 · ${formatSize(portable.size)}`;
          }
        }
      }
      if (installer?.browser_download_url) {
        for (const el of $$('[data-link="installer"]')) {
          el.href = installer.browser_download_url;
          if (el.hasAttribute("data-show-size") && installer.size) {
            el.textContent = `下载安装程序 · ${formatSize(installer.size)}`;
          }
        }
      }
    } catch {
      // Fall back quietly to the static GitHub Releases links.
    } finally {
      if (timer) clearTimeout(timer);
    }
  }
  hydrateLatestRelease();

  const tabs = $$('[role="tab"]');
  const tablist = $("[data-tabs]");
  const indicator = $(".tabs-indicator");
  const lead = $("[data-panel-lead]");
  const count = $("[data-panel-count]");
  const list = $("[data-panel-list]");
  let current = "";

  function placeIndicator(btn) {
    indicator.style.width = `${btn.offsetWidth}px`;
    indicator.style.transform = `translateX(${btn.offsetLeft}px)`;
  }

  function renderTab(key, { animate = true, focus = false } = {}) {
    const data = CATEGORIES[key];
    if (!data) return;
    current = key;
    for (const btn of tabs) {
      const on = btn.dataset.tab === key;
      btn.setAttribute("aria-selected", String(on));
      btn.tabIndex = on ? 0 : -1;
      if (on) {
        placeIndicator(btn);
        if (focus) btn.focus();
        const { scrollLeft, clientWidth } = tablist;
        if (btn.offsetLeft < scrollLeft || btn.offsetLeft + btn.offsetWidth > scrollLeft + clientWidth) {
          tablist.scrollTo({ left: btn.offsetLeft - 16, behavior: reduceMotion() ? "auto" : "smooth" });
        }
        $("#tools-panel").setAttribute("aria-labelledby", btn.id);
      }
    }
    lead.textContent = data.lead;
    count.textContent = String(data.tools.length);
    list.replaceChildren(
      ...data.tools.map(([name, desc]) => {
        const li = document.createElement("li");
        const strong = document.createElement("strong");
        const span = document.createElement("span");
        strong.textContent = name;
        span.textContent = desc;
        li.append(strong, span);
        return li;
      }),
    );
    if (animate && hasGsap && !reduceMotion()) {
      gsap.fromTo(
        [lead, count.parentElement, ...list.children],
        { y: 10, autoAlpha: 0 },
        { y: 0, autoAlpha: 1, duration: 0.5, ease: "power3.out", stagger: 0.04, overwrite: true },
      );
    }
  }

  tablist.addEventListener("click", (e) => {
    const btn = e.target.closest('[role="tab"]');
    if (btn && btn.dataset.tab !== current) renderTab(btn.dataset.tab);
  });

  tablist.addEventListener("keydown", (e) => {
    const i = tabs.findIndex((t) => t.dataset.tab === current);
    const next = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 }[e.key];
    if (next === undefined) return;
    e.preventDefault();
    renderTab(tabs[(next + tabs.length) % tabs.length].dataset.tab, { focus: true });
  });

  window.addEventListener("resize", () => {
    const btn = tabs.find((t) => t.dataset.tab === current);
    if (btn) placeIndicator(btn);
  });

  renderTab("encode", { animate: false });
  document.fonts?.ready.then(() => {
    const btn = tabs.find((t) => t.dataset.tab === current);
    if (btn) placeIndicator(btn);
  });

  let lenis = null;

  function updateNav() {
    const h = nav.offsetHeight;
    const r = privacy.getBoundingClientRect();
    nav.classList.toggle("is-scrolled", window.scrollY > 24);
    nav.classList.toggle("is-dark", r.top <= h / 2 && r.bottom >= h / 2);
  }
  window.addEventListener("scroll", updateNav, { passive: true });
  window.addEventListener("resize", updateNav);
  updateNav();
  const navOffset = () => -nav.offsetHeight;

  function scrollToTarget(target) {
    if (lenis) lenis.scrollTo(target, { offset: target.id === "top" ? 0 : navOffset() });
    else target.scrollIntoView({ behavior: reduceMotion() ? "auto" : "smooth" });
  }

  document.addEventListener("click", (e) => {
    const a = e.target.closest('a[href^="#"]');
    if (!a) return;
    const id = a.getAttribute("href").slice(1);
    const target = id ? document.getElementById(id) : null;
    if (!target) return;
    e.preventDefault();
    if (a.dataset.gotoTab) renderTab(a.dataset.gotoTab);
    scrollToTarget(target);
    if (id !== "top") target.setAttribute("tabindex", "-1");
    target.focus({ preventScroll: true });
  });

  if (!hasGsap) return;

  gsap.registerPlugin(ScrollTrigger);

  const mm = gsap.matchMedia();

  mm.add(
    {
      motion: "(prefers-reduced-motion: no-preference)",
      small: "(max-width: 600px)",
    },
    (ctx) => {
      const { motion, small } = ctx.conditions;
      if (!motion) return;

      lenis = new Lenis({ lerp: 0.1 });
      lenis.on("scroll", ScrollTrigger.update);
      const raf = (t) => lenis.raf(t * 1000);
      gsap.ticker.add(raf);
      gsap.ticker.lagSmoothing(0);

      const stage = $(".hero-stage");
      const win = $(".hero-window");
      const bg = $(".hero-bg");
      const front = $(".hero-front");
      const title = $("[data-intro-title]");

      gsap.set(win, { scale: small ? 0.94 : 0.86 });

      if (window.scrollY < 10) {
        gsap
          .timeline({ defaults: { ease: "expo.out", duration: 1 } })
          .from(".eyebrow", { y: 16, autoAlpha: 0 }, 0.1)
          .from($$(".line > span", title), { yPercent: 110, stagger: 0.08, duration: 1.1 }, 0.16)
          .from(".hero-sub, .hero-copy .actions", { y: 18, autoAlpha: 0, stagger: 0.06 }, 0.34)
          .from(win, { yPercent: 8, autoAlpha: 0, duration: 1.3 }, 0.3)
          .from(front, { y: 48, duration: 1.4 }, 0.2)
          .from(".hero-facts", { autoAlpha: 0, duration: 0.8 }, 0.8);
      }

      const finalY = () => {
        const navH = nav.offsetHeight;
        const centered = (stage.clientHeight - win.offsetHeight) / 2 + navH / 2;
        const finalTop = small ? navH + 24 : Math.max(navH + 16, centered);
        return finalTop - win.offsetTop;
      };

      gsap
        .timeline({
          defaults: { ease: "none" },
          scrollTrigger: {
            trigger: ".hero",
            start: "top top",
            end: () => `+=${window.innerHeight * (small ? 0.8 : 1.2)}`,
            pin: stage,
            scrub: true,
            invalidateOnRefresh: true,
          },
        })
        .to(win, { y: finalY, scale: 1, duration: 1 }, 0)
        .to(front, { yPercent: 24, duration: 1 }, 0)
        .to(bg, { scale: 1.08, yPercent: -3, duration: 1 }, 0)
        .to(".hero-copy", { autoAlpha: 0, duration: small ? 0.5 : 0.3 }, small ? 0.3 : 0.08)
        .to(title, { scale: 0.92, duration: 0.35 }, small ? 0.3 : 0.08)
        .to({}, { duration: 0.15 });

      for (const el of $$("[data-rise]")) {
        gsap.from($$(".line > span", el), {
          yPercent: 110,
          duration: 1,
          ease: "expo.out",
          stagger: 0.08,
          scrollTrigger: { trigger: el, start: "top 85%", once: true },
        });
      }

      gsap.set("[data-fade]", { y: 18, autoAlpha: 0 });
      ScrollTrigger.batch("[data-fade]", {
        start: "top 90%",
        once: true,
        onEnter: (batch) =>
          gsap.to(batch, { y: 0, autoAlpha: 1, duration: 0.8, ease: "power3.out", stagger: 0.06 }),
      });

      for (const fig of $$("[data-reveal-img]")) {
        gsap
          .timeline({ scrollTrigger: { trigger: fig, start: "top 82%", once: true } })
          .fromTo(
            fig,
            { clipPath: "inset(100% 0% 0% 0% round 16px)" },
            { clipPath: "inset(0% 0% 0% 0% round 16px)", duration: 1.1, ease: "expo.out" },
          )
          .from($("img", fig), { scale: 1.08, duration: 1.4, ease: "expo.out" }, 0);
      }

      gsap.from([lead, count.parentElement, ...list.children], {
        y: 12,
        autoAlpha: 0,
        duration: 0.6,
        ease: "power3.out",
        stagger: 0.04,
        scrollTrigger: { trigger: ".tools-panel", start: "top 88%", once: true },
      });

      for (const el of $$("[data-count]")) {
        const target = Number(el.dataset.count);
        const state = { v: 0 };
        el.textContent = "0";
        gsap.to(state, {
          v: target,
          duration: 1.4,
          ease: "power3.out",
          scrollTrigger: { trigger: el, start: "top 90%", once: true },
          onUpdate: () => (el.textContent = String(Math.round(state.v))),
        });
      }

      return () => {
        gsap.ticker.remove(raf);
        lenis.destroy();
        lenis = null;
      };
    },
  );
})();

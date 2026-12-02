(() => {
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const image = document.getElementById("screen-image");
  const caption = document.getElementById("screen-caption");
  const tabs = [...document.querySelectorAll(".screen-tab")];
  const preloaded = new Map();

  const preload = (src) => {
    if (!preloaded.has(src)) {
      const img = new Image();
      img.src = src;
      preloaded.set(src, img);
    }
  };

  const select = (tab) => {
    if (tab.classList.contains("active")) return;
    tabs.forEach((item) => {
      item.classList.toggle("active", item === tab);
      item.setAttribute("aria-selected", item === tab ? "true" : "false");
    });
    const src = tab.dataset.image;
    const nextCaption = tab.dataset.caption || "";
    const swap = () => {
      image.src = src;
      image.alt = tab.textContent.trim() + " screenshot";
      caption.textContent = nextCaption;
      requestAnimationFrame(() => image.classList.remove("switching"));
    };
    if (reduce) {
      swap();
    } else {
      image.classList.add("switching");
      window.setTimeout(swap, 160);
    }
  };

  tabs.forEach((tab) => {
    preload(tab.dataset.image);
    tab.addEventListener("click", () => select(tab));
  });

  document.querySelectorAll("[data-copy]").forEach((button) => {
    button.addEventListener("click", async () => {
      const text = button.dataset.copy || "";
      try {
        await navigator.clipboard.writeText(text);
      } catch {
        const helper = document.createElement("textarea");
        helper.value = text;
        helper.style.position = "fixed";
        helper.style.opacity = "0";
        document.body.appendChild(helper);
        helper.select();
        document.execCommand("copy");
        helper.remove();
      }
      const original = button.textContent;
      button.textContent = "Copied ✓";
      window.setTimeout(() => {
        button.textContent = original;
      }, 1600);
    });
  });

  const reveal = [...document.querySelectorAll(".reveal")];
  if (!reduce && "IntersectionObserver" in window) {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("in");
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.1, rootMargin: "0px 0px -48px" }
    );
    reveal.forEach((element) => observer.observe(element));
  } else {
    reveal.forEach((element) => element.classList.add("in"));
  }

  const nav = document.querySelector(".nav");
  const onScroll = () => nav.classList.toggle("scrolled", window.scrollY > 12);
  window.addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  const year = document.getElementById("year");
  if (year) year.textContent = new Date().getFullYear();

  if (!reduce) {
    const art = document.querySelector(".hero-art");
    const shot = document.querySelector(".hero-shot");
    art?.addEventListener("pointermove", (event) => {
      const rect = art.getBoundingClientRect();
      const x = event.clientX / rect.width - 0.5;
      const y = event.clientY / rect.height - 0.5;
      shot.style.transform = `rotate(${x * 1.6}deg) translate3d(${x * 7}px, ${y * -5}px, 0)`;
    });
    art?.addEventListener("pointerleave", () => {
      shot.style.transform = "";
    });
  }
})();

pub const WHATSAPP_URL: &str = "https://web.whatsapp.com/";

// Modern desktop Linux User-Agent so WhatsApp Web does not block WebKitGTK.
pub const LINUX_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub const INIT_SCRIPT: &str = r#"
(function () {
  if (window.__clientWpInitialized) return;
  window.__clientWpInitialized = true;

  function invokeTauri(cmd, args) {
    try {
      if (window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function") {
        return window.__TAURI_INTERNALS__.invoke(cmd, args || {});
      }
    } catch (_) {}
    return Promise.resolve();
  }

  // Forward Web Notifications to native Linux D-Bus notifications via Tauri.
  const NativeNotification = window.Notification;
  if (NativeNotification) {
    window.Notification = function (title, options) {
      const body = (options && options.body) ? String(options.body) : "";
      invokeTauri("send_native_notification", { title: String(title || "WhatsApp"), body });
      return {
        close: function () {},
        addEventListener: function () {},
        removeEventListener: function () {}
      };
    };
    window.Notification.permission = "granted";
    window.Notification.requestPermission = function (cb) {
      if (typeof cb === "function") cb("granted");
      return Promise.resolve("granted");
    };
  }

  // Observe document.title for unread counter like "(3) WhatsApp".
  let lastCount = -1;
  function checkUnreadCount() {
    const match = document.title.match(/^\((\d+)\)\s+/);
    const count = match ? parseInt(match[1], 10) : 0;
    if (count !== lastCount) {
      lastCount = count;
      invokeTauri("update_unread_count", { count });
    }
  }

  const titleEl = document.querySelector("title");
  if (titleEl) {
    new MutationObserver(checkUnreadCount).observe(titleEl, {
      childList: true,
      characterData: true,
      subtree: true
    });
  }
  setInterval(checkUnreadCount, 3000);
})();
"#;

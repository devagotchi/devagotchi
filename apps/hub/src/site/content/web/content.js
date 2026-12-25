// The content pages' player (`content/web/pages.rs`), the hub's own script. A YouTube video is a
// link to it until pressed; pressed, the player loads from YouTube's privacy-enhanced domain
// (www.youtube-nocookie.com) and plays. A how-to step's button plays its part of the video. With
// no script, the link opens the video on YouTube and each step says where its part is.
(function () {
  "use strict";
  var NOCOOKIE = "https://www.youtube-nocookie.com/embed/";

  function frameOf(figure) {
    return figure.querySelector("[data-youtube]") || figure.querySelector("video");
  }

  function play(frame, start, end) {
    if (!frame) return;
    if (frame.tagName === "VIDEO") {
      frame.currentTime = start || 0;
      var stop = function () {
        if (end && frame.currentTime >= end) {
          frame.pause();
          frame.removeEventListener("timeupdate", stop);
        }
      };
      frame.addEventListener("timeupdate", stop);
      frame.play();
      frame.focus();
      return;
    }
    var id = frame.getAttribute("data-youtube");
    if (!/^[A-Za-z0-9_-]{11}$/.test(id || "")) return;
    var query = "?autoplay=1&rel=0";
    if (start) query += "&start=" + Math.floor(start);
    if (end) query += "&end=" + Math.floor(end);
    var iframe = document.createElement("iframe");
    iframe.src = NOCOOKIE + id + query;
    iframe.title = frame.getAttribute("data-title") || "";
    iframe.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    iframe.allowFullscreen = true;
    iframe.referrerPolicy = "strict-origin-when-cross-origin";
    frame.replaceChildren(iframe);
    iframe.focus();
  }

  document.addEventListener("click", function (event) {
    var link = event.target.closest("a.play");
    if (link) {
      event.preventDefault();
      play(link.closest("[data-youtube]"), 0, 0);
      return;
    }
    var seek = event.target.closest("button.seek");
    if (seek) {
      var figure = document.querySelector("figure.player");
      if (!figure) return;
      figure.scrollIntoView({ block: "center" });
      play(frameOf(figure), Number(seek.dataset.start), Number(seek.dataset.end));
    }
  });

  // The steps' buttons work only with this script: shown once it runs.
  var buttons = document.querySelectorAll("button.seek");
  for (var i = 0; i < buttons.length; i++) buttons[i].hidden = false;
})();

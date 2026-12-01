const threatsCheckbox = document.getElementById("toggle-threats");
const trackersCheckbox = document.getElementById("toggle-trackers");
const statusLine = document.getElementById("status-line");

async function syncUi() {
  const data = await chrome.storage.local.get(["threatsEnabled", "trackersEnabled", "blockedCount"]);
  threatsCheckbox.checked = data.threatsEnabled !== false;
  trackersCheckbox.checked = data.trackersEnabled !== false;
  statusLine.textContent = `Blocked requests in session: ${data.blockedCount || 0}`;
}

async function applyRulesets() {
  const enableRulesetIds = [];
  const disableRulesetIds = [];
  if (threatsCheckbox.checked) {
    enableRulesetIds.push("threats");
  } else {
    disableRulesetIds.push("threats");
  }
  if (trackersCheckbox.checked) {
    enableRulesetIds.push("trackers");
  } else {
    disableRulesetIds.push("trackers");
  }
  await chrome.declarativeNetRequest.updateEnabledRulesets({
    enableRulesetIds,
    disableRulesetIds
  });
  await chrome.storage.local.set({
    threatsEnabled: threatsCheckbox.checked,
    trackersEnabled: trackersCheckbox.checked
  });
}

threatsCheckbox.addEventListener("change", applyRulesets);
trackersCheckbox.addEventListener("change", applyRulesets);
syncUi();

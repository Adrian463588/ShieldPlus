chrome.runtime.onInstalled.addListener(async () => {
  await chrome.storage.local.set({
    threatsEnabled: true,
    trackersEnabled: true,
    blockedCount: 0
  });
});

if (chrome.declarativeNetRequest.onRuleMatchedDebug) {
  chrome.declarativeNetRequest.onRuleMatchedDebug.addListener(async () => {
    const data = await chrome.storage.local.get(["blockedCount"]);
    await chrome.storage.local.set({ blockedCount: (data.blockedCount || 0) + 1 });
  });
}

export const notificationTypes: Record<string, string> = {
  editBufferNotification: "NOTIFICATION_TYPE_NOTIFY_ON_EDITBUFFFER_CHANGE",
  settingsChangedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_SETTINGS_CHANGE",
  shellPromptReturnedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_PROMPT",
  locationChangedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_LOCATION_CHANGE",
  processChangeNotification: "NOTIFICATION_TYPE_NOTIFY_ON_PROCESS_CHANGED",
  keybindingPressedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_KEYBINDING_PRESSED",
  windowFocusChangedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_FOCUS_CHANGED",
  historyUpdatedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_HISTORY_UPDATED",
  localStateChangedNotification: "NOTIFICATION_TYPE_NOTIFY_ON_LOCAL_STATE_CHANGED",
  eventNotification: "NOTIFICATION_TYPE_NOTIFY_ON_EVENT",
  accessibilityChangeNotification: "NOTIFICATION_TYPE_NOTIFY_ON_ACCESSIBILITY_CHANGE",
};

export function requestEnvelope(id: bigint, kind: string, value: unknown) {
  return { id: id.toString(), [kind]: value };
}

export function routeNotification(subscriptions: Map<string, string>, kind: string, value: unknown) {
  return [...subscriptions].filter(([, type]) => type === notificationTypes[kind] || type === "NOTIFICATION_TYPE_ALL")
    .map(([id]) => ({ id, notification: { [kind]: value } }));
}

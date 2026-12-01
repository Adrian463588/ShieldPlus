import { Channel, invoke } from '@tauri-apps/api/core';

export type AssistantAction =
  | 'quickScan' | 'fullScan' | 'smartScan' | 'customScan' | 'scanStatus' | 'lastReport'
  | 'cleanup' | 'storage' | 'definitions' | 'windowsUpdates' | 'drivers' | 'deviceHealth';

export type OllamaInventory = {
  version: string | null;
  installationDetected: boolean;
  models: {
    name: string;
    size: number;
    quantization: string | null;
    cloud: boolean;
    supportsTools: boolean;
  }[];
};

export type ChatMessage = { role: 'user' | 'assistant'; content: string };
export type ChatEvent =
  | { type: 'text'; value: string }
  | { type: 'proposal'; value: AssistantAction };

export const getOllamaInventory = () => invoke<OllamaInventory>('get_ollama_inventory');
export const assistantShortcut = (prompt: string) =>
  invoke<AssistantAction | null>('assistant_shortcut', { prompt });
export const cancelOllamaChat = (id: string) => invoke<boolean>('cancel_ollama_chat', { id });
export function chatWithOllama(
  request: { id: string; model: string; cloudConsent: boolean; messages: ChatMessage[] },
  onEvent: (event: ChatEvent) => void,
) {
  const events = new Channel<ChatEvent>();
  events.onmessage = onEvent;
  return invoke<boolean>('chat_with_ollama', { request, events });
}

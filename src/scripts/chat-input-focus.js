import { hostPlatform } from './util/host-identity.js';

const CHAT_TEXT_FOCUS_ATTRIBUTE = 'data-tt-text-focus';

export function getChatInput() {
    const textarea = document.getElementById('send_textarea');
    if (!(textarea instanceof HTMLTextAreaElement)) {
        throw new Error('Expected #send_textarea to exist');
    }

    return textarea;
}

export function focusChatInput({ cursor = 'preserve' } = {}) {
    const textarea = getChatInput();
    textarea.focus();

    if (cursor === 'end') {
        const selectionEnd = textarea.value.length;
        textarea.setSelectionRange(selectionEnd, selectionEnd);
    }
}

/** #chat is marked from a text field's focusin to the next focusout; style.css hides #form_sheld. */
export function installChatInputYield() {
    const chat = document.getElementById('chat');
    if (!chat) {
        throw new Error('Expected #chat to exist');
    }

    /** @param {FocusEvent} event */
    const mark = (event) => {
        const holdsText = event.type === 'focusin' && /** @type {Element} */ (event.target).matches(':read-write');
        chat.toggleAttribute(CHAT_TEXT_FOCUS_ATTRIBUTE, holdsText);
    };
    chat.addEventListener('focusin', mark);
    chat.addEventListener('focusout', mark);
}

export function installChatInputBlurOnHide() {
    if (hostPlatform() !== 'android') return;

    const textarea = getChatInput();
    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'hidden' && document.activeElement === textarea) {
            textarea.blur();
        }
    });
}

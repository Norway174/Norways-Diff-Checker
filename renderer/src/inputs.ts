import type { CompareTab, Input, Mode } from './types';

export type Side = 'left' | 'right';
type Target = Pick<CompareTab, 'left' | 'right' | 'type' | 'welcome'>;
type Plan =
  | { kind: 'place'; side: Side }
  | { kind: 'open'; type: Mode; left: Input | null; right: Input | null; reuse: boolean }
  | { kind: 'pair'; preferred?: Mode; reuse: boolean }
  | { kind: 'incompatible' };

// Files advertise Text as a manual fallback. Don't automatically diff binary data as text.
export function supports(input: Input, mode: Mode) {
  if (!input.types.includes(mode)) return false;
  return mode !== 'text' || input.types.length === 1 || /\.(txt|csv|tsv)$/i.test(input.name);
}

export function autoCompareType(inputs: Input[], preferred?: Mode): Mode | null {
  const accepts = (mode: Mode) => inputs.every(input => supports(input, mode));
  if (!inputs.length) return null;
  if (preferred && accepts(preferred)) return preferred;
  if (accepts('text') && inputs.every(item => item.types.length === 1 || /\.txt$/i.test(item.name))) return 'text';
  return (['folders', 'documents', 'images', 'excel', 'text'] as Mode[]).find(accepts) ?? null;
}

export function planInputs(inputs: Input[], target?: Target, side?: Side): Plan {
  const preferred = target?.welcome ? undefined : target?.type;
  if (inputs.length > 2) {
    return { kind: 'pair', preferred, reuse: Boolean(target && (target.welcome || (!target.left && !target.right))) };
  }
  const type = autoCompareType(inputs, preferred);
  if (!type) return { kind: 'incompatible' };
  const reuse = Boolean(target?.welcome || (target && !target.left && !target.right && target.type === type));
  if (inputs.length === 2) return { kind: 'open', type, left: inputs[0], right: inputs[1], reuse };

  const item = inputs[0];
  const slot = side ?? (target?.left ? 'right' : 'left');
  if (target?.welcome) {
    const left = slot === 'left' ? item : target.left;
    const right = slot === 'right' ? item : target.right;
    if (!left || !right) return { kind: 'place', side: slot };
    const common = autoCompareType([left, right]);
    return common ? { kind: 'open', type: common, left, right, reuse: true } : { kind: 'incompatible' };
  }
  if (target && !target[slot]) {
    const left = slot === 'left' ? item : target.left;
    const right = slot === 'right' ? item : target.right;
    const common = left && right && autoCompareType([left, right], preferred);
    if (common && common !== preferred) return { kind: 'open', type: common, left, right, reuse: true };
  }
  // A targeted file with an unknown extension can still pass a content probe.
  const probe = side && item.types.length === 1 && item.path && item.types[0] === 'text' && target?.type !== 'folders';
  if (target && (type === target.type || probe)) {
    return { kind: 'place', side: slot };
  }
  return { kind: 'open', type, left: slot === 'left' ? item : null, right: slot === 'right' ? item : null, reuse };
}

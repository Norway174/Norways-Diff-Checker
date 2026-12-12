import test from 'node:test';
import assert from 'node:assert/strict';
import { autoCompareType, planInputs } from '../renderer/src/inputs.ts';

const file = (name, ...types) => ({ id: name, name, path: name, types });
const text = file('notes.txt', 'excel', 'text');
const csv = file('rows.csv', 'excel', 'text');
const image = file('photo.png', 'images', 'text');
const snapshot = { ...file('clipboard.png', 'images'), temporary: true };
const pdf = file('report.pdf', 'documents', 'images', 'text');
const folder = file('directory', 'folders');
const inline = { name: 'Pasted text', types: ['text'], text: 'Hello' };
const welcome = { welcome: true, type: 'text', left: null, right: null };

test('single inputs, simultaneous pairs and sequential inputs agree on mode', () => {
  for (const [item, type] of [[text, 'text'], [csv, 'excel'], [image, 'images'], [snapshot, 'images'],
    [pdf, 'documents'], [folder, 'folders'], [inline, 'text']]) {
    assert.equal(planInputs([item]).type, type);
    assert.deepEqual(planInputs([item], welcome), { kind: 'place', side: 'left' });
    const second = { ...item, id: 'second' };
    const sequential = planInputs([second], { ...welcome, left: item });
    assert.deepEqual(sequential, { kind: 'open', type, left: item, right: second, reuse: true });
    assert.deepEqual(planInputs([item, second], welcome), sequential);
    assert.deepEqual(planInputs([item], { ...welcome, right: second }), sequential);
  }
});

test('auto detection respects compatible preferences and avoids binary text fallback', () => {
  assert.equal(autoCompareType([text, text], 'excel'), 'excel');
  assert.equal(autoCompareType([text, inline]), 'text');
  assert.equal(autoCompareType([pdf, image]), 'images');
  assert.equal(autoCompareType([pdf, pdf], 'images'), 'images');
  assert.equal(autoCompareType([text, csv]), 'excel');
  assert.equal(autoCompareType([image, text]), null);
  assert.equal(planInputs([folder, text], welcome).kind, 'incompatible');
  assert.equal(planInputs([folder], { ...welcome, left: image }).kind, 'incompatible');
});

test('explicit side wins, untargeted replacement uses Changed, complete pairs open separately', () => {
  const full = { type: 'images', left: image, right: snapshot };
  assert.deepEqual(planInputs([snapshot], full, 'left'), { kind: 'place', side: 'left' });
  assert.deepEqual(planInputs([snapshot], full), { kind: 'place', side: 'right' });
  assert.deepEqual(planInputs([snapshot], { ...full, left: null }), { kind: 'place', side: 'left' });
  assert.equal(planInputs([image, snapshot], full).reuse, false);
  assert.equal(planInputs([folder], full).reuse, false);
  assert.equal(planInputs([folder, folder], { type: 'folders', left: null, right: null }).reuse, true);
});

test('a PDF opened first can still pair with a screenshot', () => {
  assert.deepEqual(planInputs([snapshot], { type: 'documents', left: pdf, right: null }),
    { kind: 'open', type: 'images', left: pdf, right: snapshot, reuse: true });
});

test('mixed batches offer a chooser even if only two inputs match', () => {
  assert.equal(planInputs([image, folder, snapshot], welcome).kind, 'pair');
});

test('hover targets either side before automatic placement resumes', () => {
  assert.deepEqual(planInputs([image], welcome, 'right'), { kind: 'place', side: 'right' });
  const partial = { ...welcome, left: image };
  assert.deepEqual(planInputs([snapshot], partial, 'left'), { kind: 'place', side: 'left' });
  assert.deepEqual(planInputs([snapshot], partial), { kind: 'open', type: 'images', left: image, right: snapshot, reuse: true });
});

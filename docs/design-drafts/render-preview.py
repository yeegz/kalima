#!/usr/bin/env python3
"""Render a canvas board as a standalone browser preview."""

import argparse
from pathlib import Path
import re

BOARDS = {"main": "App.dc.html", "onboarding": "Onboarding.dc.html"}
RUNTIME = r"""
class DCLogic {
  constructor(props) { this.props = props; this.state = {}; }
  setState(change) {
    Object.assign(this.state, typeof change === 'function' ? change(this.state) : change);
    render();
  }
}
"""
RENDERER = r"""
const params = new URLSearchParams(location.search);
const comp = new Component({ dark: params.has('dark'), failDownload: params.has('fail-download') });
const root = document.getElementById('root');
const template = document.getElementById('board');
const binding = /\{\{([^}]+)\}\}/g;
const callbacks = new WeakMap();

function get(scope, expression) {
  const path = expression.trim();
  if (path === 'true' || path === 'false') return path === 'true';
  return path.split('.').reduce((value, key) => value?.[key], scope);
}

function interpolate(value, scope) {
  return value.replace(binding, (_, name) => String(get(scope, name) ?? ''));
}

function build(node, scope, parent) {
  if (node.nodeType === Node.TEXT_NODE) {
    parent.append(interpolate(node.data, scope));
    return;
  }
  if (node.nodeType !== Node.ELEMENT_NODE) return;
  const children = (context, target) => [...node.childNodes].forEach(child => build(child, context, target));
  const expression = (name) => node.getAttribute(name).replace(/[{}]/g, '');
  if (node.localName === 'sc-if') {
    if (get(scope, expression('value'))) children(scope, parent);
    return;
  }
  if (node.localName === 'sc-for') {
    const name = node.getAttribute('as');
    for (const item of get(scope, expression('list')) || []) {
      const context = Object.create(scope);
      context[name] = item;
      children(context, parent);
    }
    return;
  }

  const element = document.createElementNS(node.namespaceURI, node.localName);
  const events = {};
  for (const attribute of node.attributes) {
    if (attribute.name.startsWith('on') && attribute.value.includes('{{')) {
      const handler = get(scope, expression(attribute.name));
      if (typeof handler === 'function') events[attribute.name] = handler;
    } else {
      element.setAttribute(attribute.name, interpolate(attribute.value, scope));
    }
  }
  for (const [event, handler] of Object.entries(events)) element[event] = handler;
  callbacks.set(element, events);
  children(scope, element);
  parent.append(element);
}

function patchChildren(parent, next) {
  const expected = [...next.childNodes];
  for (const [index, node] of expected.entries()) {
    const current = parent.childNodes[index];
    if (!current) {
      parent.append(node);
    } else if (node.nodeName !== current.nodeName || node.dataset?.step !== current.dataset?.step) {
      current.replaceWith(node);
    } else if (node.nodeType === Node.TEXT_NODE) {
      if (node.data !== current.data) current.data = node.data;
    } else {
      for (const name of current.getAttributeNames()) {
        if (!node.hasAttribute(name)) current.removeAttribute(name);
      }
      for (const { name, value } of node.attributes) {
        if (current.getAttribute(name) !== value) current.setAttribute(name, value);
      }
      if (current instanceof HTMLInputElement && current.value !== node.value) current.value = node.value;
      const events = callbacks.get(node);
      for (const event of Object.keys(callbacks.get(current) || {})) {
        if (!(event in events)) current[event] = null;
      }
      for (const [event, handler] of Object.entries(events)) current[event] = handler;
      callbacks.set(current, events);
      patchChildren(current, node);
    }
  }
  while (parent.childNodes.length > expected.length) parent.lastChild.remove();
}

let activeStep;
let activeLayout;
let resizeMotion;

function render() {
  const next = document.createDocumentFragment();
  const view = comp.renderVals();
  const panel = root.querySelector('.onboarding-window');
  const layout = JSON.stringify([view.stepNumber, view.moreOpen, view.modelsOpen, view.micsOpen, view.micHelp, view.tryDone, view.modelReady]);
  const changingLayout = panel && activeLayout !== layout && !matchMedia('(prefers-reduced-motion: reduce)').matches;
  const oldHeight = changingLayout ? panel.getBoundingClientRect().height : 0;
  if (changingLayout) resizeMotion?.cancel();
  for (const node of template.content.childNodes) build(node, view, next);
  patchChildren(root, next);
  if (changingLayout) {
    const newHeight = panel.getBoundingClientRect().height;
    if (Math.abs(newHeight - oldHeight) > 1) {
      resizeMotion = panel.animate(
        [{ height: oldHeight + 'px' }, { height: newHeight + 'px' }],
        { duration: 240, easing: 'cubic-bezier(.2,.8,.2,1)' }
      );
    }
  }
  if (activeStep != null && activeStep !== view.stepNumber) root.querySelector('main h1')?.focus({ preventScroll: true });
  activeStep = view.stepNumber;
  activeLayout = layout;
}
render();
comp.componentDidMount?.();
addEventListener('pagehide', () => comp.componentWillUnmount?.(), { once: true });
"""

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("board", choices=BOARDS)
parser.add_argument("output", type=Path)
args = parser.parse_args()
source = Path(__file__).with_name("canvas-project") / BOARDS[args.board]
board = source.read_text()
head = board.split("<helmet>", 1)[1].split("</helmet>", 1)[0]
markup = board.split("</helmet>", 1)[1].split("</x-dc>", 1)[0]
logic = board.split("data-dc-script", 1)[1].split(">", 1)[1].rsplit("</script>", 1)[0]
title = re.search(r"<title>([^<]+)</title>", board)[1]
args.output.write_text(
    '<!doctype html>\n<html lang="en"><head><meta charset="utf-8">\n'
    '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
    f'<title>{title}</title>{head}</head><body>\n'
    f'<template id="board">{markup}</template><div id="root"></div>\n'
    f'<script>{RUNTIME}{logic}{RENDERER}</script></body></html>\n'
)

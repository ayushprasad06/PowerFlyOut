// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { Coffee, LockKeyhole, Moon, Power, RotateCw } from "lucide-react";
import { chai, coffee } from "./project";

function TeaCup() {
  return (
    <svg width="23" height="23" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M6 6c-1-1.5 1.5-2 1-3m5 3c-1-1.5 1.5-2 1-3" />
      <path d="M2 10h16v4a8 7 0 0 1-16 0zM18 11h1.5a3 3 0 0 1 0 6h-2M2 22h16" />
      <path d="M10 10v3l-2 2v3h4v-3l-2-2" />
    </svg>
  );
}

export function SupportLinks() {
  return (
    <div className="support-links">
      <div>
        <a href={coffee} target="_blank" rel="noreferrer" aria-describedby="coffee-payment">
          <Coffee size={20} aria-hidden="true" /> Buy me a coffee
        </a>
        <small id="coffee-payment">International payments</small>
      </div>
      <div>
        <a className="tea-link" href={chai} target="_blank" rel="noreferrer" aria-describedby="tea-payment">
          <TeaCup /> Buy me a tea
        </a>
        <small id="tea-payment">UPI · Google Pay, PhonePe, Paytm</small>
      </div>
    </div>
  );
}

export function IconPacks() {
  return (
    <section className="icon-packs">
      <div className="pack-preview" aria-hidden="true">
        <Power />
        <Moon />
        <LockKeyhole />
        <RotateCw />
        <Coffee className="pack-cup" />
      </div>
      <h2>Something new is brewing.</h2>
      <p>
        New icon packs are in the works. The developer is working hard,
        but his battery is running a little low.
      </p>
      <p className="battery-note"><span aria-hidden="true" /> Developer battery: 5%</p>
      Choose your preferred charging method.
      <SupportLinks />
      <footer>
        No subscription. No ads.<br />
        Just a developer running on caffeine.
      </footer>
    </section>
  );
}

/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * ANALYZERS ▸ TIMECODE READERS: the M752R with its two receivers and compare, then four single-input M752R modules
 * (user, 2026-12-23: the reader "should be moved to the analyzer section and there should be more than one").
 *
 * Why a separate file: the readers analyze; index.ts is the LTC (Linear Timecode) rack of the generators.
 */

import './ltc.css';
import { patchRack } from '../../src/modules/rack-patch';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { boardSource } from '../../src/modules/board-parts';
import { racks } from '../../src/audio/engine/racks';
import { ltc } from './ltc';
import { tcrHtml, paintTcr, runTcr, tcrExtra, singleReaderHtml, paintSingleReaders } from './TCR';
import { popOutTcr } from './tcr-page';

/** The receivers of the single-input modules. Why: receivers 0 and 1 belong to the M752R with the compare. */
const SINGLE_READERS = [2, 3, 4, 5];

/** The view of the timecode readers. Why: the XTM (Ward-Beck XTM console) makes one for the stage (src/app.ts). */
export class ReadersView {
  constructor(private rackElement: HTMLElement) {}
  /** The stamp of the last reply that was drawn. Why: the faces are drawn again only for a new reply. */
  private stamp = -1;

  /** Starts the poll and the listeners, and draws the rack. */
  build(): this {
    ltc.onChange(() => this.render());
    ltc.watch(this.rackElement);
    racks.onChange(drawWhenShown(this.rackElement, () => this.render())); // The flows that the receivers offer.
    racks.watch(this.rackElement);
    this.render();
    this.rackElement.addEventListener('change', (changeEvent) => {
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-rx]');
      if (select) void ltc.setReader(select.value, +(select.dataset.ltcRx || 0));
    });
    this.rackElement.addEventListener('click', (clickEvent) => {
      const pop = (clickEvent.target as HTMLElement).closest<HTMLButtonElement>('button[data-tcr-pop]');
      if (pop) popOutTcr(pop.dataset.tcrPop === 'tcrc');
    });
    // Hold the model number of the M752R with the compare: its circuit board has the raw audio.
    boardSource({ root: this.rackElement, of: (moduleElement) => (moduleElement.classList.contains('tcr-mod') && !moduleElement.dataset.tcrSingle ? { open: async () => tcrExtra() } : null) });
    shownFrames(this.rackElement, () => this.paint());
    return this;
  }

  /** Draws the rack again (only the modules that changed). */
  private render(): void {
    this.stamp = -1;
    patchRack(this.rackElement, `<div class="wbs-bay ltc-bay">${tcrHtml()}${SINGLE_READERS.map(singleReaderHtml).join('')}</div>`);
    this.paint();
  }

  /** Draws the screens at each frame while the rack shows. Why: the timecodes run live. */
  private paint(): void {
    if (ltc.stamp !== this.stamp) { this.stamp = ltc.stamp; paintTcr(this.rackElement); paintSingleReaders(this.rackElement); }
    runTcr(this.rackElement);
  }
}

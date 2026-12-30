// Original synthetic example. People, product and events are invented.
export const SAMPLE = [
  {
    name: 'Launch channel', kind: 'chat',
    content: `09:02 Priya: Morning. Goal today is to close the open questions on the help-centre search.
09:05 Tomas: [index] Decided: we build the index nightly from the docs export.
09:11 Wen: [rollout] Agreed, support team gets it first.
09:20 Ada: [support] We'll staff a morning check after the nightly build decision.
09:40 Ada: exports took 50 minutes again last night, FYI
10:15 Tomas: [index] Switching to on-publish updates instead of nightly. Editors can't wait a day.
10:22 Priya: [hosting] We'll run it on the shared cluster given the budget decision.
11:03 Wen: Fine, single sign-on it is.
11:30 Ada: [rollout] Going with a public beta instead of support team first, after the index decision.`,
  },
  {
    name: 'Meeting notes', kind: 'notes',
    content: `# Help-centre search, written up afterwards
- [index] Switching to on-publish updates instead of nightly.
- [index] Decided: we build the index nightly from the docs export.
- [rollout] Agreed, support team gets it first.
- [ranking] Decided: keyword ranking for launch.
- [ranking] Approved: semantic reranking behind a flag.
- Ada to check export timing.`,
  },
] as const;

export type Testimonial = {
  author: string;
  avatar: string;
  source?: string;
  zh: string;
  en: string;
};

// Excerpts from GitHub issues, pull requests and discussions, and from the
// WeChat user groups. `zh` is the user's own wording, with `……` marking a cut
// and WeChat emoticon codes dropped; `en` is a translation of it. GitHub
// entries carry a `source` link; group messages have no public address.
//
// The wall is currently empty; the commented entry below is the format
// template. The homepage hides the testimonial section while this array is
// empty, so uncommenting or appending entries brings it back. Avatars live
// under docs-site/static/img/avatars/ and are referenced by file name.
export const testimonials: Testimonial[] = [
  // {
  //   author: 'wfion',
  //   avatar: 'wfion.webp',
  //   source: 'https://github.com/nyakang/nyaterm/pull/323#issuecomment-5042826650',
  //   zh: '软件真的很好用，是从windterm出来以后 找到最好用的软件！',
  //   en: 'It really is good to use — the best software I have found since leaving WindTerm!',
  // },
];
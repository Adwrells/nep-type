#include "composition.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <iostream>
using namespace neptype;

static void ok(Composition& c, const Intent& i) {
    assert(i.kind == Kind::Mark || i.kind == Kind::Commit);
    assert(c.acknowledge(i.generation, true));
}
int main() {
    Composition c, other;
    auto a = c.character(u'm'); assert(a.kind == Kind::Mark && a.text == u"m");
    assert(c.character(u'a').kind == Kind::Block); // pending host transaction
    assert(!c.acknowledge(a.generation + 1, true));
    ok(c, a);
    auto b = c.character(u'a'); ok(c, b);
    auto stale = c.choose(u"म", a.generation); assert(stale.kind == Kind::Block);
    auto selected = c.choose(u"म", c.generation()); assert(selected.text == u"म"); ok(c, selected);
    assert(c.original().empty());
    for (char16_t ch : std::u16string(u"https://a.com")) ok(c, c.character(ch));
    auto space = c.boundary(u' '); assert(space.text == u"https://a.com "); ok(c, space);
    for (char16_t ch : std::u16string(u"ma")) ok(c, c.character(ch));
    auto fail = c.interrupt(); assert(fail.text == u"ma" && fail.forward_after_commit);
    assert(c.acknowledge(fail.generation, false)); assert(c.original() == u"ma");
    assert(c.choose(u"म", fail.generation).kind == Kind::Block);
    auto retry = c.interrupt(); ok(c, retry);
    assert(c.original().empty());
    ok(other, other.character(u'x')); assert(other.original() == u"x" && c.original().empty());
    auto del = other.backspace(); assert(del.text.empty()); ok(other, del);
    assert(other.backspace().kind == Kind::Pass);
    assert(c.character(u'न').kind == Kind::Pass);
    for (int i = 0; i < 128; ++i) ok(c, c.character(u'a'));
    auto capped = c.character(u'b');
    assert(capped.kind == Kind::Commit && capped.forward_after_commit && capped.text.size() == 128);
    ok(c, capped);
    assert(!c.acknowledge(capped.generation, true));
    auto proposal = c.character(u'x');
    assert(c.acknowledge(proposal.generation, false));
    assert(c.original().empty());
    assert(c.choose(u"x", proposal.generation).kind == Kind::Block);
    // A word taken up again keeps its caret: ma|le + i is mai|le.
    Composition w;
    auto mid = w.resume(u"male", 2, u'i'); assert(mid.kind == Kind::Mark && mid.text == u"maile" && mid.tail == 2); ok(w, mid);
    auto forged = w.character(u'x'); auto moved = forged; moved.tail = 0;
    assert(forged.text == u"maixle" && !w.matches_pending(moved)); ok(w, forged);
    auto erased = w.backspace(); assert(erased.text == u"maile" && erased.tail == 2); ok(w, erased);
    for (int i = 0; i < 3; ++i) ok(w, w.backspace());
    assert(w.original() == u"le" && w.tail() == 2 && w.backspace().kind == Kind::Pass && !w.has_pending());
    assert(w.resume(u"male", 2, u'i').kind == Kind::Block); // a word is already being typed
    auto done = w.interrupt(); assert(done.text == u"le" && done.tail == 0); ok(w, done);
    assert(w.tail() == 0 && w.resume(u"ab", 3, u'c').kind == Kind::Block && w.resume(u"", 0, u'c').kind == Kind::Block);
    std::cout << "PASS: composition transaction, originals, context isolation, stale candidate, failure and literal boundary\n";
}

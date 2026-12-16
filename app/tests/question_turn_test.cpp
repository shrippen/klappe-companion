// When Android's question for a permission is over (platform/question_turn.h). Built and run with
// the desktop app (CMakeLists.txt): a failure fails the build.
#include "question_turn.h"

#include <cstdio>

namespace {

using Focus = QuestionTurn::Focus;
using Step = QuestionTurn::Step;

constexpr int kLooksWithoutQuestion = QuestionTurn::kQuestionMs / QuestionTurn::kLookMs;

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL question_turn: %s\n", what);
        failures++;
    }
}

// Whether every one of `looks` with this focus says to wait.
bool waits(QuestionTurn &turn, Focus focus, int looks)
{
    for (int n = 0; n < looks; n++) {
        if (turn.look(focus) != Step::Wait) {
            return false;
        }
    }
    return true;
}

// The Pixel 4, 16.12.2026: the question comes a moment after it was asked for.
void overWithTheAnswer()
{
    QuestionTurn turn;
    check(waits(turn, Focus::Here, 4), "the question is not there yet");
    check(waits(turn, Focus::Gone, 3), "the question is there");
    check(turn.look(Focus::Here) == Step::Over, "answered");
}

// The first version gave up after three seconds with the question still on the screen.
void aPersonMayThinkLong()
{
    QuestionTurn turn;
    check(waits(turn, Focus::Gone, 10 * kLooksWithoutQuestion), "no end while it is open");
    check(turn.look(Focus::Here) == Step::Over, "answered late");
}

void noQuestionNoWaitForEver()
{
    QuestionTurn turn;
    check(waits(turn, Focus::Here, kLooksWithoutQuestion - 1), "it may still come");
    check(turn.look(Focus::Here) == Step::Over, "none came");
}

}

int main()
{
    overWithTheAnswer();
    aPersonMayThinkLong();
    noQuestionNoWaitForEver();
    return failures == 0 ? 0 : 1;
}

//######################
// Generated code
// Everything above is kept
//######################

#include "Grafcet.h"

//######################
// Action symbol definitions
//######################

#define ACT(void * context) (do_something();)

//######################
// Condition symbol definitions
//######################

#define COND(void * context) (return x > 0;)

//######################
// Step and Transition definitions
//######################

void build_grafcet() {
auto *s1 = new Step();
s1->action = []{
    ACT;
};
s1->synchronizing = false;
s1->context = STEP_CONTEXT;

auto *t1 = new Transition();
t1->condition = []{
    COND;
};
t1->synchronizing = false;
t1->context = TRANSITION_CONTEXT;
s1->addChild(t1);

GLOBAL_CONTEXT->state_machine->setInitialStep(s1);
}
//######################
// End of generated code
// Everything below is kept
//######################

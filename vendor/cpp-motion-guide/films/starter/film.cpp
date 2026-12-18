#include "film.hpp"

// Two lenses see a single continuous 3D action. Replace this function for your film.
void stage(Scene& s, Beat& t) {
    const double x=-4.8+2.4*t.seconds;  // 2.4 metres per second
    const double phase=fmod(t.seconds,.8)/.8;
    const V centre{x,.48+3.136*phase*(1-phase),0};
    if(t.shot==0) s.camera({-2.8+2*t.u,1.2,7},{-2.25,1,0},34);
    else          s.camera({x+.45,.46,2.8},mix(centre,V{x,1,0},.7),41);
    s.group=GROUND;
    s.box({},{0,-.1,0},{80,.2,50},0xb6b3a1);
    s.group=SET;
    for(int i=-12;i<=12;i++)s.box({},{i*1.0,1.5,-3},{.35,3,.3},0x557282);
    if(s.empty)return;
    s.group=LEAD;
    s.ball({},centre,{.48,.48,.48},0xe75a27,rz(-x/.48),16);
}
const Film film{24,{{"Wide",48,stage},{"Track",48,stage}}};

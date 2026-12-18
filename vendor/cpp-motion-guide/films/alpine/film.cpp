#include "film.hpp"

// ALPINE  /  An air racer and a camera travelling together for one loop.
// For a different shot, first try changing the lens or the bank in fly().
namespace {
constexpr int frames = 120;
constexpr double tau = 2*pi;
constexpr C orange = 0xff511b, cream = 0xfff3cc, navy = 0x1a2840;

// Fixed colors let us choose which side of a ridge stays in shadow.
constexpr C ink(C paint) { return 0x1000000u | paint; }

// Connect two oval stations along the nose-to-tail axis.
struct Section { double x, y, height, width; };
void shell(Scene& s, Frame f, Section a, Section b, C paint) {
    auto point = [&](Section q, double u) {
        return f({q.x, q.y+q.height*cos(u), q.width*sin(u)});
    };
    for (int i=0; i<12; ++i) {
        double u = tau*i/12, v = tau*(i+1)/12;
        s.quad(point(a,u), point(a,v), point(b,v), point(b,u), paint);
    }
}

void racer(Scene& s, Frame f, double phase) {
    s.group = LEAD;
    const Section body[] = {
        {-3.72,.16,.055,.06}, {-3.42,.15,.18,.12}, {-2.62,.09,.29,.23},
        {-2.24,.06,.34,.27}, {-.45,0,.57,.50}, {.92,.02,.62,.54},
        {1.86,.035,.55,.495}, {2.06,.035,.49,.45}, {2.24,.035,.39,.37}
    };
    for (int i=0; i<8; ++i)
        shell(s,f,body[i],body[i+1],i==2 || i==6 ? cream : orange);

    // Racing stripe along each flank.
    for (int side : {-1,1}) {
        for (int i=2;i<=4;++i) {
            Section a=body[i], b=body[i+1];
            V left{a.x,a.y+.065,(a.width+.011)*side};
            V right{b.x,b.y+.065,(b.width+.011)*side};
            s.quad(f(left),f(right),f(right+Y*.061),f(left+Y*.061),ink(0xffdfac));
        }
        for (int i=0;i<3;++i)
            s.box(f,{1.21+i*.20,.05,(.537-i*.011)*side},{.09,.21,.025},navy,rz(.26));
    }

    // Canopy, its dark sill and one narrow arch of painted metal.
    s.ball(f,{-.39,.43,0},{1.06,.25,.39},navy,{},14);
    s.ball(f,{-.36,.51,0},{.91,.53,.377},0x244662,{},16);
    shell(s,f,{-.80,.49,.485,.352},{-.74,.49,.50,.365},orange);
    s.beam(f,{-.22,.986,.17},{.17,.913,.135},.026,.012,ink(0xbaf6ff),5);

    // Low wings, contrasting tips and a smaller pair of tail planes.
    for (int side : {-1,1}) {
        Frame wing = f.at({0,-.18,0},rx(-.052*side));
        auto panel = [&](double z, double end, C color) {
            auto edge = [&](double distance, bool leading) {
                return wing({leading ? 1.0-.245*distance : -.91+.04*distance,
                             0, side*distance});
            };
            V a=edge(z,false), b=edge(z,true), c=edge(end,true), d=edge(end,false);
            V ridge = wing.b.y*.096;
            s.quad(a,b+ridge,c+ridge,d,color);
            s.quad(a,d,c,b,color);
            s.quad(b,c,c+ridge,b+ridge,color);
            s.tri(d,c,c+ridge,color);
        };
        panel(.10,3.10,orange);
        panel(3.10,3.46,cream);
        panel(3.46,3.62,orange);
        panel(3.62,3.81,cream);
        panel(3.81,4.43,orange);
        s.quad(f({-3.72,.15,0}),f({-2.31,.15,0}),f({-3.05,.14,1.4*side}),
               f({-3.55,.14,1.4*side}),ink(0xe54b20));
    }
    s.quad(f({-3.64,.21,0}),f({-2.33,.30,0}),f({-3.18,1.43,0}),f({-3.57,1.43,0}),ink(0xc63118));
    s.quad(f({-3.57,1.43,0}),f({-3.18,1.43,0}),f({-3.30,1.60,0}),f({-3.57,1.60,0}),cream);

    // The spinner turns 25 times per second. A 24 fps camera samples
    // one extra revolution per second, so the blades remain readable.
    Frame prop = f.at({2.31,.035,0},rx(phase*125));
    s.beam(f,{2.18,.035,0},{2.32,.035,0},.396,.35,navy,12);
    for (int i=0;i<3;++i) {
        Frame blade = prop.at({},rx(tau*i/3));
        s.beam(blade,{0,.24,0},{0,1.23,.055},.096,.058,navy,5,.46);
        s.beam(blade,{0,1.23,.055},{0,1.34,.06},.058,.024,cream,5,.46);
    }
    shell(s,f,{2.35,.035,.338,.338},{2.62,.035,.211,.211},orange);
    shell(s,f,{2.62,.035,.211,.211},{2.74,.035,0,0},orange);
}

// Model the sun, then three layers of folded mountains. Positions are
// relative to a camera tracking the plane. Distant peaks barely drift.
void peak(Scene& s, V base, double h, double w, C light, C dark, unsigned seed) {
    V top=base+V{w*(noise(seed)-.5)*.5,h,0};
    V fold=base+V{(.5-noise(seed+17))*.8*w,0,w*.28};
    for (int side : {-1,1}) {
        V foot=base+X*(side*w);
        V prev{}, last{};
        for (int k=0;k<=6;++k) {
            V rim=mix(foot,fold,k/6.);
            V cap=mix(top,rim,k==6 ? .29 : .12+.24*noise(seed+k+74));
            if (k) {
                s.tri(top,last,cap,ink(side<0 ? 0xfff5d6 : 0x98bfce));
                s.quad(last,prev,rim,cap,ink(side<0 ? light : dark));
            }
            last=cap; prev=rim;
        }
    }
}

void valley(Scene& s, double u) {
    s.group = BACKDROP;
    const V sun{34,5.6,-142};
    for (int i=0;i<64;++i) {
        auto edge=[&](int k){return sun+V{cos(tau*k/64),sin(tau*k/64),0}*16.5;};
        s.tri(sun,edge(i),edge(i+1),ink(0xfffada));
    }
    const double tops[] = {3,8,-3,1,-8,-4,-9,-1,8,0};
    for (int i=0;i<10;++i) {
        peak(s,{(i-4.4)*16,-38.,-98.-(i%3)*5},38+tops[i],40,0x749eae,0x3d6789,i+81);
    }
    s.group=SET;
    for (int i=-4;i<=6;++i) {
        int k=(i+6)%3;
        peak(s,{i*17.-51*u,-29.,-45.-k*2.},22.4+noise(k+9)*6,31,0x375d7c,0x193754,k+91);
    }
    s.quad({-80,-23,-68},{80,-23,-68},{80,-42,-68},{-80,-42,-68},ink(0x294368));
    for (int i=-4;i<=6;++i) {
        int k=(i+6)%3;
        V p{i*10.-30*u,-25.,-11.-k};
        V crest=p+V{-2.,18.45+noise(77+k)*4.1,.5};
        V toe=p+V{-8,0,4};
        s.tri(crest,p-X*33,toe,ink(0x173554));
        s.tri(crest,toe,p+X*33,ink(0x09223d));
    }
    // The forest fills the nearest edge of the frame.
    for (int i=-45;i<=134;++i) {
        int k=(i+80)%80;
        double x=(i-80*u)*.32+.16*noise(k+11);
        double y=-6.2+.84*cos(tau*k/80)+.24*cos(tau*k/20)+.32*noise(k+32);
        double h=.48+noise(k+123)*.88;
        V p{x,y,-6};
        s.tri(p-X*.36,p+Y*h,p+X*.36,ink(0x0b2034));
        s.tri(p-X*.25+Y*(h*.52),p+Y*(h*1.28),p+X*.25+Y*(h*.52),ink(0x0b2034));
        s.quad(p-X*.34,p+X*.34,p+X*.34-Y*3,p-X*.34-Y*3,ink(0x0b2034));
    }
}

void fly(Scene& s, Beat& t) {
    double u = double(t.frame)/frames;
    double a = tau*u;
    t.shadows = false;
    // Extrapolate the sky gradient to bring the blue down near the horizon.
    s.high={-168,107,222}; s.low={255,216,169};
    s.farFog=230; s.sun={.57,.97,.35};

    const double lens = 38;
    const double bank = .31+.21*sin(a);
    s.camera({0,1.35,15.25},{0,.36,0},lens,.025*sin(a));
    valley(s,u);
    if (s.empty) return;
    V center{.55+.42*sin(a),.21+.31*cos(a),.53*sin(a)};
    Basis attitude = ry(-.63-.12*cos(a))*rz(.085-.048*sin(a))*rx(bank);
    racer(s,{center,attitude},a);
}
} // namespace

const Film film{24,{{"Alpine pass",frames,fly}}};

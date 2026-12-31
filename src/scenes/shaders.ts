import type { SceneId } from '../shared/types'

// R size, T seconds, M pointer (0..1, y up), C five palette colours, P the scene's three sliders.
export const HEADER = `#version 300 es
precision highp float;
uniform vec2 R; uniform float T; uniform vec2 M; uniform vec3 C[5]; uniform vec3 P;
out vec4 O;
float h1(float n){return fract(sin(n*127.1)*43758.5453);}
float h2(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 h22(vec2 p){return vec2(h2(p),h2(p+71.7));}
float no(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);
 return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*no(p);p=mat2(1.6,1.2,-1.2,1.6)*p+3.1;a*=.5;}return s;}
float grain(){return (h2(gl_FragCoord.xy+fract(T)*61.)-.5)*.014;}
`

const tide = `
void main(){
  vec2 p=gl_FragCoord.xy/R.y; float px=1./R.y;
  float r=mix(.07,.2,P.y), st=r*.5, amp=r*.42*P.z;
  vec2 m=vec2(M.x*R.x/R.y,M.y);
  float j0=floor((p.y-r-amp)/st)-1.;
  vec3 col=C[4]; float shade=0.;
  for(int k=0;k<9;k++){
    float j=j0+float(k), off=mod(j,2.)*r;
    float i=floor((p.x-off)/(2.*r)+.5);
    vec2 c=vec2(i*2.*r+off,j*st);
    float swell=fbm(c*1.7+vec2(T*.12,-T*.05));
    float near=exp(-dot(c-m,c-m)*14.);
    c.y+=amp*sin(T*.9+c.x*5.+swell*7.)+near*r*.55;
    float d=length(p-c);
    if(d<r){
      float q=d/r, aa=px/r*1.2;
      float id=h2(vec2(i,j)+9.);
      vec3 a=mix(C[0],C[1],smoothstep(.34,.66,swell)), b=C[2];
      if(id>.93) a=C[3];
      a=mix(a,C[1],near*.5);
      float ring=q*4.; float f=fract(ring);
      float line=smoothstep(.22+aa*4.,.22,1.-f)*step(q,1.);
      if(q<.25) line=smoothstep(.12-aa,.12+aa,q)*line; 
      col=mix(a,b,line);
      col*=1.-.16*smoothstep(.2,1.,(c.y-p.y)/r+.55);
      col+=.05*smoothstep(.2,1.,(p.y-c.y)/r);
      break;
    }
    shade=max(shade,1.-smoothstep(0.,r*.22,d-r));
  }
  col*=1.-shade*.34;
  O=vec4(col+grain(),1);
}`

const papercut = `
float H(vec2 p){
  vec2 m=vec2(M.x*R.x/R.y,M.y);
  vec2 q=p*1.15+vec2(T*.018,T*.011);
  vec2 w=vec2(no(q*1.3+T*.03),no(q*1.3+5.2-T*.025));
  vec2 k=q*1.15+w*.95; return (no(k)*.62+no(k*2.1+7.)*.27+no(k*4.3+2.)*.06)*1.75-.36+.16*exp(-dot(p-m,p-m)*9.);
}
vec3 ramp(float x){x=clamp(x,0.,1.)*4.;int i=int(min(x,3.));return mix(C[i],C[i+1],smoothstep(0.,1.,x-float(i)));}
void main(){
  vec2 p=gl_FragCoord.xy/R.y;
  float N=floor(mix(5.,13.,P.y)), deep=mix(.004,.026,P.z);
  float h=H(p)*N, lv=floor(h), sh=0.;
  // Sample toward the light: any higher sheet there throws its shadow on this one.
  for(int i=1;i<=7;i++){
    float k=float(i)/7.; float a=H(p+vec2(-.62,.78)*deep*k*2.2)*N;
    sh=max(sh,smoothstep(.0,.22,a-(lv+1.))*(1.-k*.75));
  }
  vec3 col=ramp((lv+.5)/N);
  float e=fwidth(h), f=h-lv;
  col+=.12*(1.-smoothstep(e,e*2.6,f))*step(0.,lv);
  col*=1.-sh*.42;
  col+=(no(p*420.)-.5)*.028;
  O=vec4(col,1);
}`

const rain = `
vec3 bg(vec2 p,float bl){
  vec3 c=mix(C[0]*.75,C[1],smoothstep(-.1,1.1,p.y+.18*sin(p.x*2.+1.)));
  c+=C[2]*.34*exp(-pow((p.y-.12)*3.1,2.))*(.5+P.z); float n=mix(8.,26.,P.z);
  for(float i=0.;i<26.;i++){
    if(i>=n)break;
    float a=h1(i+1.),b=h1(i+31.),s=h1(i+77.);
    float dir=a>.5?1.:-1.;
    vec2 q=vec2(mod(a*7.+dir*T*(.012+.03*b)*(1.+s),2.4)-.2,.06+.62*b*b+.14*s);
    float r=mix(.035,.12,s)*(.3+bl*.8);
    float d=length(p-q);
    vec3 k=s<.45?C[2]:(s<.75?C[3]:C[4]);
    float disc=smoothstep(r,r*(1.-.55*bl)-.004,d);
    c+=k*disc*(.3+.35*smoothstep(r*.5,r,d))*(.85+.15*sin(T*.6*b+i))*mix(2.6,1.55,bl);
  }
  return c;
}
// One sheet of falling drops: xy bends the view, z is how much of the fog it wiped.
vec3 layer(vec2 uv,float t){
  vec2 g=vec2(6.5,1.6); vec2 q=uv*g; q.y+=t*.55; q.y+=h1(floor(q.x))*7.;
  vec2 id=floor(q),f=fract(q)-.5; vec3 n=vec3(h2(id),h2(id+5.),h2(id+9.));
  float on=step(n.z,P.y*.85+.08);
  float x=(n.x-.5)*.6; x+=sin(uv.y*16.+n.y*6.)*.09*(.5-abs(x));
  float ti=fract(t*.5*(.6+n.y*.5)+n.z), y=(smoothstep(0.,.82,ti)*smoothstep(1.,.82,ti)-.5)*.86;
  vec2 d=(f-vec2(x,y))/g*vec2(1.,.8);
  float r=.031*(.6+.6*n.x);
  float drop=smoothstep(r,r*.45,length(d))*on;
  float tr=smoothstep(.03,0.,abs(f.x-x)/g.x*2.2)*smoothstep(y-.02,y+.06,f.y)*smoothstep(.5,y,f.y)*on;
  vec2 bd=vec2((f.x-x)/g.x,(fract(uv.y*34.)-.5)/34.);
  float bead=smoothstep(.0055*(1.3-n.y),.001,length(bd))*tr;
  return vec3(-d*drop*13.-bd*bead*20.,max(max(drop,bead),tr*.55));
}
vec3 still(vec2 uv){
  vec2 q=uv*23.,id=floor(q),f=fract(q)-.5,n=h22(id);
  float life=fract(T*.05*(.5+n.x)+n.y);
  float s=smoothstep(0.,.05,life)*smoothstep(1.,.3,life)*step(n.x,P.y*.75);
  vec2 d=f-(n-.5)*.55; float m=smoothstep(.27*s,.06*s,length(d))*step(.05,s);
  return vec3(-d*m*.55,m);
}
void main(){
  vec2 p=gl_FragCoord.xy/R.y; float t=T*.45;
  vec3 a=layer(p,t),b=layer(p*1.6+3.3,t*1.25),c=still(p);
  vec2 n=a.xy+b.xy*.7+c.xy*.9; float clear=clamp(max(max(a.z,b.z),c.z),0.,1.);
  vec2 m=vec2(M.x*R.x/R.y,M.y); 
  float wipe=smoothstep(.16,.02,length(p-m))*.6;
  vec3 col=bg(p+n*1.3+(M-.5)*.02,mix(1.,.12,max(clear,wipe)));
  float fog=(1.-max(clear,wipe));
  col=mix(col,mix(C[1],vec3(1),.18),fog*.16);
  float l=dot(n,vec2(-.5,.8)); col+=smoothstep(.02,.22,l)*.34; col-=smoothstep(.02,.24,-l)*.18;
  col*=1.-.35*pow(length(gl_FragCoord.xy/R-.5)*1.2,2.5);
  O=vec4(col+grain(),1);
}`

const valley = `
float ridge(float x,float s,float k){return no(vec2(x*k,s))*.6+no(vec2(x*k*2.3,s+4.))*.27+no(vec2(x*k*6.1,s+9.))*.1;}
void main(){
  vec2 p=gl_FragCoord.xy/R.y; float as=R.x/R.y, px=1.5/R.y;
  vec2 par=(M-.5)*.06;
  float dark=1.-dot(C[0],vec3(.33))*1.7;
  vec2 sun=vec2(as*.64,mix(.4,.86,P.y))-par*.3;
  vec3 sky=mix(C[1],C[0],smoothstep(.3,1.05,p.y));
  float d=length(p-sun);
  sky=mix(sky,C[4],clamp(.62*exp(-d*4.2)+.18*exp(-d*1.6),0.,.8)*mix(1.,.5,smoothstep(.2,.7,dark)));
  float st=h2(floor(p*R.y/2.6)); sky+=step(.9988,st)*max(dark,0.)*smoothstep(.45,.9,p.y)*(.5+.5*sin(T*2.+st*9e3));
  sky=mix(sky,mix(C[4],vec3(1),.55),smoothstep(.062+px,.062,d));
  float cl=fbm(vec2(p.x*1.3-T*.02,p.y*7.)); 
  sky=mix(sky,mix(C[1],C[4],.55),smoothstep(.52,.78,cl)*.5*smoothstep(.35,.6,p.y)*smoothstep(1.,.75,p.y));
  vec3 col=sky;
  for(float i=0.;i<7.;i++){
    float f=i/6.;
    float x=p.x+par.x*(1.+i*1.6)+i*13.7, base=mix(.44,-.05,pow(f,.85));
    float y=base+ridge(x,i*7.3,mix(1.6,2.3,f))*mix(.34,.25,f)-par.y*f*.5;
    if(i>3.){
      // Conifers: jittered triangles standing along the nearer ridges.
      float tw=mix(.011,.03,(i-4.)/2.);
      for(float k=-1.;k<2.;k++){
        float c=floor(x/tw)+k, rn=h1(c+i*51.), cx=(c+.5+(rn-.5)*.7)*tw;
        float gy=base+ridge(cx,i*7.3,mix(1.6,2.3,f))*mix(.34,.25,f)-par.y*f*.5;
        float hh=tw*(1.6+2.4*rn)*step(.22,no(vec2(cx*4.,i))), v=(p.y-gy+tw*.4)/max(hh,1e-4);
        float w=tw*.52*(1.-v)*(.62+.38*fract(-v*5.));
        if(v>0.&&v<1.&&abs(x-cx)<w) y=max(y,p.y+px);
      }
    }
    float a=smoothstep(-px,px,y-p.y);
    vec3 k=mix(mix(C[1],C[2],.55),C[2],smoothstep(0.,.4,f)); k=mix(k,C[3],smoothstep(.3,1.,f));
    k=mix(k,C[4],.12*exp(-abs(p.x-sun.x)*3.)*(1.-f));
    float below=clamp((y-p.y)/mix(.26,.36,f),0.,1.);
    float mist=fbm(vec2(p.x*2.2+T*.035*(1.+f),p.y*5.+i*3.-T*.01));
    k=mix(k,mix(C[1],C[2],.3),below*smoothstep(.15,.75,mist)*P.z*1.35*(1.-f*.72));
    col=mix(col,k,a);
  }
  O=vec4(col+grain(),1);
}`

const silk = `
float F(vec2 p){
  float t=T*.11, k=mix(1.1,2.9,P.y);
  vec2 m=vec2(M.x*R.x/R.y,M.y);
  p+=.05*(p-m)*exp(-dot(p-m,p-m)*5.);
  p=mat2(.86,.5,-.5,.86)*p;
  p.x+=.32*sin(p.y*1.7+t*1.3)+.16*sin(p.y*3.9-t*1.7+p.x*1.2);
  p.y+=.22*sin(p.x*1.9-t)+.12*no(p*1.6+t);
  float a=sin(p.x*k*3.+1.6*sin(p.y*1.4+t)), b=sin(p.x*k*5.3-p.y*1.1+2.*no(p*1.3-t));
  return .5*a+.24*b+.16*sin(p.x*k*9.+p.y*2.4+a*1.5);
}
void main(){
  vec2 p=gl_FragCoord.xy/R.y; float e=.0035;
  float h=F(p); vec2 g=vec2(F(p+vec2(e,0))-h,F(p+vec2(0,e))-h)/e;
  vec3 n=normalize(vec3(-g*.13,1.));
  vec3 l=normalize(vec3(-.45,.6,.62)), l2=normalize(vec3(.75,-.2,.5));
  float df=max(dot(n,l),0.), sp=pow(max(dot(reflect(-l,n),vec3(0,0,1)),0.),mix(6.,26.,P.z));
  float rim=pow(1.-n.z,1.5);
  vec3 c=mix(C[4],C[0],smoothstep(.1,.45,df)); c=mix(c,C[1],smoothstep(.35,.8,df+h*.16));
  c=mix(c,C[2],smoothstep(.72,1.,df+h*.08)*.75);
  c+=C[3]*sp*mix(.12,.62,P.z); c+=C[2]*pow(max(dot(n,l2),0.),4.)*.13; c=mix(c,C[4],rim*.38);
  float th=sin((p.x*.86+p.y*.5)*R.y*1.1)*.5+.5; c*=.985+.02*th;
  O=vec4(c+grain(),1);
}`

const mercury = `
vec3 q0,q1,q2,q3,q4;
float sm(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float D(vec3 p){
  float d=length(p-q0)-.62; d=sm(d,length(p-q1)-.42,.6); d=sm(d,length(p-q2)-.34,.55);
  d=sm(d,length(p-q3)-.27,.55); d=sm(d,length(p-q4)-.24,.75);
  return d+.012*sin(p.x*7.+T)*sin(p.y*6.-T*.7)*sin(p.z*5.);
}
vec3 env(vec3 d){
  vec3 c=mix(C[2],C[0],smoothstep(-.7,.5,d.y+.18*sin(d.x*3.+T*.2)));
  c=mix(c,C[1],smoothstep(.35,.42,d.y)*smoothstep(.95,.8,d.y));
  c=mix(c,vec3(1),smoothstep(.12,.05,abs(d.x+.55))*smoothstep(-.5,.1,d.y));
  float k=P.z*1.3;
  c=mix(c,C[3],clamp(k,0.,1.)*smoothstep(.45,.95,dot(d,normalize(vec3(.8,-.25,.35)))));
  c=mix(c,C[4],clamp(k,0.,1.)*smoothstep(.45,.95,dot(d,normalize(vec3(-.7,-.55,.2)))));
  c=mix(c,C[2],smoothstep(.09,.03,abs(d.y-.02+.12*sin(d.x*2.)))*.8);
  return c;
}
void main(){
  vec2 p=(gl_FragCoord.xy*2.-R)/R.y; float t=T*.42, as=R.x/R.y;
  vec2 m=(M*2.-1.)*vec2(as,1.);
  q0=vec3(.22*sin(t*.7),.16*cos(t*.9),0.);
  q1=vec3(.95*cos(t*.8),.42*sin(t*1.1),.3*sin(t)); q2=vec3(-.85*sin(t*.6+1.),.5*cos(t*.8),.35*cos(t));
  q3=vec3(.7*sin(t*1.2+2.),-.62*cos(t*.7),-.2); q4=vec3(mix(vec2(.5*cos(t*1.5),.6*sin(t*1.3)),m*1.05,P.y),.25);
  float v=length(p-vec2(0,.15));
  vec3 col=mix(C[1],C[0],smoothstep(.0,1.9,v));
  float fl=smoothstep(-.35,-1.1,p.y);
  col=mix(col,C[0]*.93,fl*.6);
  float shd=exp(-pow((p.x-q0.x*1.2)*1.05,2.)*1.4-pow((p.y+1.02)*5.5,2.)); col=mix(col,C[2],shd*.38);
  vec3 ro=vec3(0,0,4.4), rd=normalize(vec3(p*.98,-4.)); float z=2.6; bool hit=false;
  for(int i=0;i<56;i++){float d=D(ro+rd*z);if(d<.0016){hit=true;break;}z+=d*.86;if(z>7.)break;}
  if(hit){
    vec3 q=ro+rd*z; vec2 e=vec2(.004,0);
    vec3 n=normalize(vec3(D(q+e.xyy)-D(q-e.xyy),D(q+e.yxy)-D(q-e.yxy),D(q+e.yyx)-D(q-e.yyx)));
    vec3 r=reflect(rd,n); float f=pow(1.-max(dot(n,-rd),0.),4.);
    vec3 c=env(r); c=mix(c,C[1],f*.7);
    c*=.72+.28*smoothstep(-.9,.3,n.y);
    float edge=smoothstep(0.,.2,dot(n,-rd));
    col=mix(col,c,edge);
  }
  O=vec4(col+grain(),1);
}`

const train = `
float px;
vec3 city(vec2 p,vec2 par){
  vec3 col=mix(C[1],C[0],smoothstep(.02,.82,p.y));
  float as=R.x/R.y;
  vec2 mo=vec2(as*.7,.62)-par*.2; float mr=mix(.05,.17,P.z), md=length(p-mo);
  col+=C[4]*.22*exp(-max(md-mr,0.)*6.);
  vec3 moon=C[4]*(.93+.07*smoothstep(.4,.6,no((p-mo)*24.)));
  col=mix(col,moon,smoothstep(mr+px,mr,md));
  float st=h2(floor(p*R.y/2.8)); col+=step(.9986,st)*smoothstep(.4,.9,p.y)*step(mr,md)*.7*(.5+.5*sin(T*2.+st*6e3));
  for(float i=0.;i<4.;i++){
    float f=i/3., w=mix(.036,.115,f), x=p.x+par.x*(1.+i*2.)+T*.0016*(i+1.)+i*7.7;
    float c=floor(x/w), u=fract(x/w), r=h2(vec2(c,i+3.)), r2=h2(vec2(c,i+13.));
    float clus=no(vec2(c*w*2.2,i*5.));
    float H=mix(.30,.10,f)+clus*mix(.34,.30,f)*(.45+.75*r)-par.y*f*.4;
    float ins=r2*.13; float in_=step(ins,u)*step(u,1.-ins*.6);
    float top=H; if(r>.72) top+=step(abs(u-.5),.17)*.022*(1.+f);
    if(r2>.8) top=max(top,H+step(abs(u-.5),px/w*1.1)*.07);
    if(p.y<top&&in_>.5){
      vec3 b=mix(mix(C[1],C[0],.55),C[2],mix(.25,1.,f)); 
      b=mix(b,b*1.22+.02,step(.62,u)*.6);
      vec2 g=vec2(w*mix(.2,.12,f),mix(.013,.021,f)); vec2 q=vec2((u-ins)*w,H-p.y-.012)/g; vec2 id=floor(q),k=fract(q);
      float fl=h2(id+vec2(c*17.,i*9.));
      float on=step(1.-P.y*mix(.42,.62,r),fl)*step(.02,sin(T*.045+fl*300.)+.96);
      float win=step(.22,k.x)*step(k.x,.8)*step(.28,k.y)*step(k.y,.78)*step(0.,id.y);
      b=mix(b,mix(C[3],C[4],fract(fl*37.)),win*on*mix(.55,1.,f));
      b=mix(b,b*.86,win*(1.-on));
      col=b;
      if(r2>.8&&length(vec2((u-.5)*w,p.y-H-.07))<.004) col=mix(C[2],vec3(1.,.3,.25),.5+.5*sin(T*2.4+c));
    }
  }
  return col;
}
vec3 view(vec2 p,vec2 par){
  vec3 col=city(p,par);
  float as=R.x/R.y, y=p.y-.115; vec3 k=C[2]*.72;
  // The viaduct and the train on it.
  float len=as*.62, head=mod(T*.21,as*2.6+len)-.1, tx=head-p.x;
  if(tx>0.&&tx<len&&y>.012&&y<.062){
    float car=len/6., cu=fract(tx/car), nose=smoothstep(0.,.05,tx);
    if(cu>.012&&cu<.988&&y<.012+.05*(.35+.65*nose)){
      vec3 b=C[4]*.9; 
      if(y>.03&&y<.05){float wu=fract(cu*7.);b=(wu>.14&&wu<.86)?C[3]:C[2];}
      else if(y<.022) b=C[1];
      col=b;
    } else if(y<.02) col=k;
  }
  col+=C[3]*.55*exp(-pow((y-.036)*26.,2.))*exp(-max(-tx,0.)*9.)*step(tx,0.)*step(-.6,tx);
  float pil=fract(p.x*2.2)-.5; float arch=length(vec2(pil/2.2,y+.105)*vec2(1.,1.35));
  if(y<.012&&(y>-.022||arch>.185)) col=k*(y>.006?1.35:1.);
  float pole=abs(fract(p.x*2.2)-.0)/2.2; pole=min(pole,abs(1.-fract(p.x*2.2))/2.2);
  if(pole<.0016&&y>0.&&y<.095) col=k; if(abs(y-.09)<px*.8) col=mix(col,k,.8);
  return col;
}
void main(){
  vec2 p=gl_FragCoord.xy/R.y; px=1.3/R.y; vec2 par=(M-.5)*.035;
  float sea=.17; vec3 col;
  vec2 q=vec2(p.x,p.y-sea);
  if(q.y>0.) col=view(q,par);
  else {
    float d=-q.y; float w=no(vec2(p.x*9.,d*150./(1.+d*9.)+T*1.1))-.5;
    vec2 s=vec2(p.x+w*d*.35,d*1.2+w*.012);
    col=mix(view(s,par),C[0],.32+d*1.2);
    col+=C[4]*.16*smoothstep(.36,.5,w)*smoothstep(0.,.05,d);
    col=mix(C[2]*.7,col,smoothstep(0.,.006,d));
  }
  O=vec4(col+grain(),1);
}`

export const FRAGMENTS: Partial<Record<SceneId, string>> = { tide, papercut, rain, valley, silk, mercury, train }

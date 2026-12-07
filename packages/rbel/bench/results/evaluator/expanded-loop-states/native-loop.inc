static V ac_0(V forms,V env){
V s1=0;
V r2=ge_eval(ge_at(forms,0),env);
if(lk_failed)return 0;
V r3=ref_map[1834];
loop4: if(++ac_turns>1024)return ac_miss();
V r5=ac_call(rd(ref_cells[312]),(V[]){r3,r2},2,env);
if(lk_failed)return 0;
V phi6;if(r5){
V r7=ge_eval(ge_at(forms,1),env);
if(lk_failed)return 0;
V r8=s1;
V r9=lk_cons(r7,r8);
if(lk_failed)return 0;
s1=r9;
V r10=ac_call(rd(ref_cells[184]),(V[]){r3,ref_map[1895]},2,env);
if(lk_failed)return 0;
V r11=r10;
r3=r11;
goto loop4;
phi6=0;}else{
phi6=0;}
V r12=s1;
V r13=ac_call(rd(ref_cells[74]),(V[]){r12},1,env);
if(lk_failed)return 0;
return r13;
}
// {'+', '<=', 'rev', 'cons', 'xdr', 'apply', 'list', 'cdr', '='}

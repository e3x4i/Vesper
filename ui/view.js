const logos={"google.com":[["#4285F4","M23 12 L23 10 H12 V14.5 H18.3 Q18 16.6 16 18 L19.7 20.8 Q23.4 17.6 23 12"],["#34A853","M19.7 20.8 Q16.8 23.4 12 23.4 Q4.6 23.4 1.8 17 L5.6 14 Q7.2 19 12 19 Q14.5 19 16 18 Z"],["#FBBC05","M1.8 17 Q-.6 12 1.8 7 L5.6 10 Q5 12 5.6 14 Z"],["#EA4335","M1.8 7 Q4.8 .6 12 .6 Q16.7 .6 20 3.7 L16.7 7 Q14.8 5 12 5 Q7.2 5 5.6 10 Z"]],"youtube.com":[["#FF243C","M0 12 Q0 5 3 4.6 Q12 3.6 21 4.6 Q24 5 24 12 Q24 19 21 19.4 Q12 20.4 3 19.4 Q0 19 0 12"],["White","M10 8 L16 12 L10 16 Z"]],"github.com":[["White","M9 23.5 A11.8 11.8 0 1 1 15 23.5 L15 20 Q15 18 14 17 Q21 16.5 19.5 10 Q19.2 9 18 8 Q18.5 6.8 18 5 Q16.4 5 14.6 6.3 Q12 5.6 9.4 6.3 Q7.3 5 6 5 Q5.5 6.5 6 8 Q3 10.5 5 14.5 Q6 16.6 10 17 L9.3 18.6 Q7 19.6 6 18 Q4 16 3.4 17 Q5 17.6 5.5 19 Q6.5 21 9 20.4 Z"]],"discord.com":[["#7985FF","M.5 17 Q.8 9 5 5 Q7 4 9 4 L10 6 H14 L15 4 Q18 4.4 20 5.5 Q23.6 11 23.6 17 Q21 19.4 17 20 L15.6 18 L18 16.7 Q12 19 6 16.7 L8.4 18 L7 20 Q3.4 19.4 .5 17 Z M6.4 12.5 A2 2.3 0 1 0 10.4 12.5 A2 2.3 0 1 0 6.4 12.5 M13.6 12.5 A2 2.3 0 1 0 17.6 12.5 A2 2.3 0 1 0 13.6 12.5"]],"mail.google.com":[["#5091FA","M1 7 L5 9 V20 H2 Q1 20 1 19 Z"],["#40BD7C","M23 7 L19 9 V20 H22 Q23 20 23 19 Z"],["#FF5753","M1 9 V6 Q1 3 4 4.7 L12 11 L20 4.7 L23 9 L12 16 Z"],["#FFD15C","M19 5.4 L20 4.7 Q23 3 23 6 V9 L19 12 Z"]]},curves=[["pencil",295,218,230,249,247,338,219,398,1,9,1],["pencil",305,217,235,278,267,370,222,438,1,12,1.4],["hairShade",281,265,244,329,291,406,246,495,9,16,1.26],["pencil",281,335,267,394,281,461,237,503,1,12,1.4],["pencil",384,198,441,235,424,277,465,251,1,9,0.2],["pencil",413,271,441,300,424,368,461,399,1,11,0.7],["pearl",1370,186,1516,227,1453,13,1612,-12,3,18,0.1],["glow",1426,209,1511,185,1550,28,1704,64,5,31,0.3],["lilac",1445,212,1548,191,1553,58,1708,48,10,38,0.5],["pearl",1440,209,1555,140,1614,212,1701,103,4,27,0.95],["glow",1217,215,1152,229,1116,312,1083,280,2,12,1.2],["pearl",1180,273,1119,350,1094,420,1039,392,3,16,1.4],["lilac",1512,334,1589,420,1692,279,1700,237,14,33,0.3],["pearl",1493,342,1551,436,1675,307,1698,303,4,26,0.61],["copper",1477,342,1511,435,1619,441,1710,394,4,32,0.82],["violet",1287,333,1370,469,1512,549,1719,430,15,45,1.03],["lilac",1305,366,1431,512,1539,530,1706,441,8,42,1.18],["pearl",1375,403,1484,488,1629,555,1705,442,3,36,1.58],["copper",1455,346,1502,506,1597,540,1711,521,3.6,38,1.42],["violet",1330,429,1423,652,1613,524,1703,581,12,28,0.45],["lilac",1297,637,1376,540,1488,683,1654,500,9,32,1.66],["pearl",1332,614,1446,563,1528,694,1669,491,3,37,1.91],["violet",1276,634,1422,574,1490,848,1703,702,14,35,2.05],["lilac",1270,634,1451,583,1483,871,1707,683,3,32,2.2]];

'use strict';
const __listeners=[];
window.__vesperRecv=data=>{for(const fn of __listeners)fn({data})};
const api={
 postMessage:msg=>{fetch('https://vesper.internal/ipc',{method:'POST',body:JSON.stringify(msg)}).catch(()=>{})},
 addEventListener:(_,fn)=>__listeners.push(fn)
};
const $=s=>document.querySelector(s),$$=s=>[...document.querySelectorAll(s)];
const send=(action,value,id,extra={})=>api.postMessage({action,value,id,...extra});
const logo='<svg viewBox="12 43 234 175" fill="currentColor"><path d="M12,43 L66,43 L132,169 L106,218 Z M116,218 L202,43 L246,43 L157,218 Z M90,43 L165,43 L131,109 Z"/></svg>';
const esc=s=>String(s??'').replace(/[&<>"']/g,x=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[x]));
const glyph=n=>`<i aria-hidden="true">&#x${n};</i>`;
// Built-in provider icons also work on offline start pages.
const engineIcons=['','AAABAAIAEBAAAAEAIAB5AwAAJgAAACAgAAABACAAUAcAAJ8DAACJUE5HDQoaCgAAAA1JSERSAAAAEAAAABAIBgAAAB/z/2EAAANASURBVDiNpZNNTFsFAMd/76t9rx+UsZYCGTNsIytVsXGGA5qNmAjG0Ok+OsXNuIMas4MnT4o6g4bTYnYw7jCnS/QAZHMmbBlKluzCphlK5mAbAcamlKyUQt+jtH19Hx6MZpz93f6X3+n/g/+J8OiYTe0KObLysikqRz3F9WeVcsVTUr1rjs9z04vTr66YVxqGx4sCuBsELgj39rW1CtWevkDjzqT60mHU5icRbBvbKmOvrmKODrF669qIvZr/aFvLjXHhU5z/BHOH2p6SNkdGwq8cjUqxXVTSM6xfGcYYHESMBAkeeofgiylYnGPpu5O5tfRMsuXc5BiAeG/PHlUO+ftq33gvaksa6SMdWOlZNn1wkoYz55DDtegDp/irpx3TWCOServGH6k/PptsigKIVqPdEYi3JcXGGJkP30Lt7kHb/y4KoD3dTrj/NJ5YHEJBMn3HsMNbCTXFXyAQTg6mkMQKbq+3qwdjZACpfivSa8e4PZ1leaWA48KkZwfLWiOyK+NKGsblAZTnDyAGQnvjk3FJpGgm5Ooa9KGvkULViKEwur5OJmciCpDOLFNqqMX/hA81plL+5WeUphZESdpdVaVLslYu+SVfACuTRaxrxLOWIxGvQ7H+xJkfYq9gU9zxALPawV1SyN+YBcdFFgkthm1Briieius6indnM1ZBpzh5nWjnQTDuYM+8T26sFtv1IdYoFCZcxFAEx1yn4rJgZiVXNP3qWOnuTdTnunBWsli3fvvnIb527HA/eANomoKdFnBWdYIH3oRCAWxnKpxVHVFx7W/Kl76nqqsHwTCwp+9iAkib8FTtQ/gjwsV1l/lFG3G5SLDzINbV8wjF0pfNMzOmLD+sXDCU6WHt/lR39PMz5E8c5/dfB/lKuYSl51lOZpmvdei/bZD4+BTkFliauDaa0x9cfQxccfvoeN61jN7sD6cfSppM3bcX8W/egmWVEVSN1+V2DrsdxE6cR/BB5uwXufLC4ieJH+/nN7ZwJNEqaDWfVcef6RY6X6UYDhGoieIt2RhT49iXByjM3fnJ0fXeba0TG1v4l7HUFq1Ord9dcb29brGc0MqlgKl4zYpPvS5jnzXN/IXHh6ZWHq3xb489Z7RfaFfAAAAAAElFTkSuQmCCiVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAYAAABzenr0AAAHF0lEQVRYhZ2XX2xT9xXHP7/r6z+x48Qhc1lCWWzKopFOqluHDW0SCZuElmpIqaASoRXwMCL2MNE1PGyTNog6qXsoLbBpMHgBNAqVyBaaqbDugaSaSlXwlq4hrNkgzhgOYEJMnFw7zvX97eHa13bsFLrzZJ/7+53v95x7/l3BY8p4Z7sv65rptCHapCSEQgCJDwBBAoOoFAxL5JAtXdMf7B9MPI5d8UjgresCSH2PVOROC/AxRMIJBXtv8OxH0f+LwHhnu4+qmX1SilfyOteaMO617VS1hFH9DShuLwCGliQTHWN+YgztyiDp65ECESEOKim9N9g/XDEiFQmMb10XkCxcAgIA1es3UbdlF6q/8fOcsUSPx5g+d5zZDwbyqqjAvqFSNMoIjG9bG5KG8UcgoPobWd7zBo6mZsvThxfOkB6NoMcn0eMxABSPF0dTM+7WdjytbRZRPR5j8rXd+XNRoSgvBN++MrwkgWLPves3sWzHqyhuL3o8xtztKE6HE0NLMndlCC0yiDGXrBiB6rZN1G02I2ZoSeJHetGuDlaMRAmBm1vD40DA3drO8p43AHh44Qwzl87je/nHiIYmHLXLcDgc6PEYU6fezBsuE8Xtxbelm9qOLgDuH+0lOTRgkkhnn83nhM3yvuu5t0B8T/U38uWfHkbYnUz3HWP6zG8wZh6g/fU9tEvnma+px/nkKhw1dVR/ayN2fyOZiTEMrTQaciFD6pPLIKCqJYyrJczc5b9gaEmftNtch0dif7YikAv9OMDKw++i+ht5eOEMD04dsAw6NnRS/+IPcdXVV/S4yMMyWba9h9qOLjITY9z+ybZc6O3B4NmPogqAwcI+MLNd9Teix2Mk+o4VwDteouEHP1sS3AR5dckqSZw7hh6P4Whqpnr9JgAMufAKgDK+M+QTsBOgbssuAKb7jhcSrO4Jlm/7EZ/+8w7vf/AZs9p8GcC/J6a4PDrFQkd3RQKGliR+tJdiDKGwY7wz5FOzaaVTwWwyee9ni0Jp+8Z3UVUVj8fJxpbKHq5uqmd1Uz2GVs+tPm/F6kiPRjC0JKq/EVdLmPRoxJd12TsVgWgDcK9tB2Du6lDJRfvK1RbIrDbPnXjl0vvtqQ+5PHof15pwxecAD987A4C71cSyYbSpQhBCgjPXbMrKyuWxfvb8coDqKie9PRupdjtLjn0YiQLwNX/DkgTyLbqqxSQphQip5NqtI2ASyEyMlVxayHU7gG+HAwBl4AC/P2Rm9/S5EQAUF1Q/DVUrIX4RjDTo8UkAVIukDKj5CWcNlkXvT0/OWL+3b24tPMgmYepPoJUS9j75Gd5uUGtyXt8ywYFC685hIfGpZa4sljtRMpkMDoejVD/6EmRiZcdVOxiGCZwcgdlrn29eRZBA4jO0JIrba1VCXsTkBKlUqpRAaswCT92Ce+dNL9UaMDIFjxdL8fg2jZNQgCiAfm/x+8nJ5DjzD6dLdY4GsJnGbC5QcimhzywNDlhTNRPNvzYRVZF8AoRS1yM4As241oRJj0ZKLmo3rsFXAgWFzQvNv4Obe3H4Y6zcBZl4KbhaC5l7cLe/oMuX+nwu0YWUw4qBHIRC+dU+31XG3Bj5GF3XS5XuZvj6u+iebpLXAGmCqrUmkeSImf3F4mltoxgL5JBqcxn9ct72Vno04tPjseJOZV0Uk1Hm5uaora0tI5ccgcSFMnWZFM8Zy3ba6FeCJ4YTEk6COQMA/Lv3oXi8hdvj10gnpioati8aQP9qsPHfeqVEp3i8JXMGQMCJYP9wQgFQZPYgwOzQAJnoGKq/kbrNpYMldfM6ALMLST598Hfm9FkAXC3PMeVV0JyCP3zTzq87HFwMlVZ33ebuCnMm2wugAgTPDkdvdIUPCcmeu2/uZcWvTlPT0YUxl2Q6N5aNkY9JrfsOF28PcHL8CABP1z7DvfQd4i86MbIGQhEIKIlA3eZu05aWZPK13QBIyaFV7wxHAayTijO7H4jmVy0A35Zu6rf3oHi8iMko6XRpjf1j6m/c0XI9Q0BWzwLwoFqgeLzUb+/Bt8WMZPxIr7WcPvVOxFr1LQLBE8MJQXYDEJ0dGuDugb0YWpKaji5WvH6a6pWrSE1P8VTNV5FSmlExDOy6HbtuJ/CfecLX01TfT7HM/iVWvH7a8jx+tHgpzW4oduKRa3nDz48W1mxdJy1TvPz+9/HYa9gb+gXPPrEWMLcegJrnu6yOl5kY4+6BvUVrefaF4NvDS6/lFomtoYDEVvgwKVqzwUzEaru30lWTaDzGdN/x4sUmKshuCJ413/sjCeTlRlf4oJDsyf93tYRxt7bjbGrGEWgu6e36vUlS1yNoVwdLeoiUHFLms/u/0KdZseSisR/Y8aizRVYT0uCkIrIHK3n9hQhYRDpDvqxL6VQQ7QjxDMjSz3NEVEgxnCU7ZEsb/Ut5vFj+B4mSK5j/ya9iAAAAAElFTkSuQmCC','AAABAAEAICAAAAEAIACoEAAAFgAAACgAAAAgAAAAQAAAAAEAIAAAAAAAABAAABILAAASCwAAAAAAAAAAAAD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD+0k4S/NFTevzNUtb6yFL/98JQ//W8Tv/ytEz/76tIuO6hREf///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A/tVSNv7UVeT80VX/+81T//rIUv/3wlD/9bxO//K0TP/vq0n/76JG/++YQrjwijcS////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP/WUzb+1lby/tRW//zRVf/7zVP/+shS//fCUP/1vE7/8rRM/++rSf/uokb/75hD//COP/Lxgzp6////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD/108S/9dX8v7WVv/+1Fb//NFV//vNU//6yFL/98JQ//S8Tv/ytEz/7qtJ/+6hRf/umEP/8I4///CEO//xezfH8HEyJP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP/YVInrk0Tz310u6dxTKffjcDbn8adK9vrIUv/3wlD/9LxO//K0TP/uq0n/7qFF/+6XQv/vjT7/74M7/+96N//ucDLy7mYsWP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A64RB7N9PI//fTiH/304h/99OIf/fUCT/5XE67vfCUP/0vE7/8bNL/+6qSf/toUX/7ZZB/+6MPf/ugjn/7ng1/+xuMP/qZSz/4381vf///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APerRWHkWiz/41Qk/+NUJP/jVCT/41Qk/+NUJP/jVCT/98JPR/S7TOTxs0v/7apI/+ygRP/slkH/7Ys8/+yAN//rdjP/6Wwt/+dhKP/jWyT31NxgQP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A6nAwUudbJ//nWyf/51sn/+dbJ//nWyf/51sn/+dbJ/////8A////APGySInsqUfy7J9D/+uUP//riTr/6n41/+lzMP/maCr/410k/95THv/V212w////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wDqYStF6mEr/+phK//qYSv/6mEr/+phK//qYSv/6mEr/////wD///8A////AOynRCTqnUC46ZI9/+mHOP/nezP/5XAt/+JkJv/eWB//2FAZ99bbWv/V3F8Q////AP///wD///8A////AP///wD///8A////AP///wD///8A////AO1oLUXtaC3/7Wgt/+1oLf/taC3/7Wgt/+1oLf/taC3/////AP///wD///8A////AP///wDnkDpH5oQ01uR4L//hbCn/3V8h/9hTGv/VbyHq19pV/9XbXED///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A724vRe9uL//vbi//724v/+9uL//vbi//724v/+9uL/////8A////AP///wD///8A////AP///wD///8A4HMqetxnJPLXWRv/1GMZ7dvOQv/Z2k//1ttYQP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wDyczFF8nMx//JzMf/yczH/8nMx//JzMf/yczH/8nMx/////wD///8A////AP///wD///8A////AO3NGxDp0BRg5MYctt2wIv/f1jT/3NhA/9rZSv/Y2lNA////AP///wD///8A////AP///wD///8A////AP///wD///8A////APR6MkX0ejL/9Hoy//R6Mv/0ejL/9Hoy//R6Mv/0ejL/////AP///wD///8A////APbEKhDzxyWQ78of/+vOGP/n0RT/5NMh/+HVLf/e1zn/29hF/9naTjD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A9YAzRfWAM//1gDP/9YAz//WAM//1gDP/9YAz//WAM/////8A////AP///wD///8A+MMswPXFKP/xyCL/7cwc/+nQFf/l0hr/49Qm/+DWMv/d1z/g////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD3hzRF94c0//eHNP/3hzT/94c0//eHNP/3hzT/94c0/////wD///8A////APzAMiD5wi7/98Qq//TGJv/wyiD/7M4Z/+fREv/k0h//4dQr/97WN4D///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APiNNUX4jTX/+I01//iNNf/4jTX/+I01//iNNf/4jTX/////AP///wD///8A/b8zkPvBMP/4wyz/9sUp//LII//uyx3/6s8W/+bSGP/j0yTQ4NUwEP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A+pI2RfqSNv/6kjb/+pI2//qSNv/6kjb/+pI2//qSNv////8A////AP///wD9vzTw/L8y//rBL//3wyv/9MYn//DJIP/szRr/6NET8OXSHTD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD7mDdF+5g3//uYN//7mDf/+5g3//uYN//7mDf/+5g3/////wD///8A/r42UP6+Nf/9vzP/+8Ax//nCLf/2xCn/88ck/+/LHsDrzxcQ////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APudN0X7nTf/+503//udN//7nTf/+503//udN//7nTf/////AP///wD/vTew/r41//6+NP/9vzP/+sEv//jDLMD1xShA////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A+qA4RfqgOP/6oDj/+qA4//qgOP/6oDj/+qA4//qgOP////8A////AP+9N/D/vTb//r41//2/NOD8wDFQ////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD5ozhF+aM4//mjOP/5ozj/+aM4//mjOP/5ozj/+aM4/////wD///8A/703MP+9N8D+vjZg////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APmnOUX5pzn/+ac5//mnOf/5pzn/+ac5//mnOf/5pzn/////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A+ao5RfmqOf/5qjn/+ao5//mqOf/5qjn/+ao5//mqOf////8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD5rTlF+a05//mtOf/5rTn/+a05//mtOf/5rTn/+a05/////wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APixOkX4sTr/+LE6//ixOv/4sTr/+LE6//ixOv/4sTr/////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A97M6RfezOv/3szr/97M6//ezOv/3szr/97M6//ezOfH///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD3tztF97c7//e3O//3tzv/97c7//e3O//3tzv/97c6hv///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////APa6O0X2ujv/9ro7//a6O//2ujv/9ro7//a6Oob///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A9b08RfW9PP/1vTz/9b08//W9O9T1vTs0////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD1wD4S9b871PW/O/H1vzp2////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A////AP///wD///8A///////AH///gAf//wAD//4AAP/+AAB//gAAP/wAAB/8AwAf/AOAD/wD4A/8A/gP/APwD/wDwA/8A8Af/AOAH/wDgB/8A4A//AMAf/wDAf/8Awf//AMf//wD///8A////AP///wD///8A////AP///wH///8D////D////////8='];
const engineIcon=i=>engineIcons[i]?'<img alt="" width="20" height="20" src="data:image/x-icon;base64,'+engineIcons[i]+'">':brand('google.com');
const engines=['Google','DuckDuckGo','Bing'],walls=['Mist','Ember','Paper','Veil','Custom'];
const wallFiles=['mist.png','ember.jpg','paper.jpg','veil.jpg'];
const addr=$('#address'),query=$('#query'),body=document.body,strip=$('#strip'),sky=$('#sky');
const elClock=$('#clock'),elClockTime=$('#clock div'),elClockDate=$('#clock span'),elPillBadge=$('#pill i'),elScene=$('#scene'),elEngine=$('#engine'),elQuick=$('#quick'),elStart=$('#start'),elError=$('#error'),elFindbar=$('#findbar'),elIncog=$('#incog');
const isPopup=location.search.includes('popup=1');
if(isPopup)body.classList.add('popup-mode');
let state={},prefs={},panel='',category=0,menuId=0,library={},customStamp=0,quickKey='',sceneKey='',ready=false,frameId=0,paused=true,lastTime=0,time=0;
let vault={unlocked:false,denied:false,count:0,items:[]},vaultFilter='',vaultEditing=null,vaultShown=new Map(),secretSeq=0,hideTimer;
function clearSecrets(){
 ++secretSeq;clearTimeout(hideTimer);vaultShown.clear();vaultEditing=null;
 const field=$('#vPass');if(field)field.value='';
 for(const code of $$('.vmeta code'))code.textContent='••••••••';
}
const icons=new Map(),drafts=new Map();
const favUrl=(host,sz=32)=>`https://www.google.com/s2/favicons?domain=${encodeURIComponent(host)}&sz=${sz}`;
const brand=(host,sz=32)=>{
 const h=host.replace(/^www\./,'');
 const parts=logos[h];
 if(Array.isArray(parts))return '<svg viewBox="0 0 24 24">'+parts.map(([c,d])=>`<path fill="${prefs.theme>=2?(h.includes('youtube')&&c=='White'?'var(--bg)':'currentColor'):c}" fill-rule="evenodd" d="${d}"/>`).join('')+'</svg>';
 if(h&&h.includes('.'))return `<img class="fav" alt="" referrerpolicy="no-referrer" src="${esc(favUrl(h,sz))}">`;
 return glyph('e774');
};
function bindFavFallback(root,fallbackHost){
 root.querySelectorAll('img.fav').forEach(img=>{
   img.onerror=()=>{
     if(!img.dataset.fb&&fallbackHost){
       img.dataset.fb='1';
       img.src=favUrl(fallbackHost,32);
     }else{
       const g=document.createElement('i');g.setAttribute('aria-hidden','true');g.innerHTML='&#xe774;';
       img.replaceWith(g);
     }
   };
 });
}
const wall=i=>i===4?(prefs.custom?`https://vesper.internal/local/custom.${prefs.custom}?v=${customStamp}`:''):`https://vesper.internal/builtin/${wallFiles[i]||'mist.png'}`;
const action=k=>$('[data-act="'+k+'"]');
$$('.brand').forEach(x=>x.innerHTML=logo);
const svgPaths={
 back:'<path d="M15 18l-6-6 6-6"/>',
 forward:'<path d="M9 18l6-6-6-6"/>',
 reload:'<path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/>',
 stop:'<path d="M18 6L6 18M6 6l12 12"/>',
 home:'<path d="M3 10.5L12 3l9 7.5"/><path d="M5.5 9.5V20h13V9.5"/>',
 bookmark:'<path d="M12 3.5l2.7 5.5 6.1.9-4.4 4.3 1 6-5.4-2.9-5.4 2.9 1-6-4.4-4.3 6.1-.9z"/>',
 shield:'<path d="M12 3l7 3v5c0 4.5-3 8.2-7 10-4-1.8-7-5.5-7-10V6l7-3z"/><path d="M9.5 12l1.8 1.8 3.5-3.6"/>',
 downloads:'<path d="M12 4v11"/><path d="M7.5 11.5L12 16l4.5-4.5"/><path d="M5 20h14"/>',
 favorites:'<path d="M6 4h12a1 1 0 0 1 1 1v15l-7-4-7 4V5a1 1 0 0 1 1-1z"/>',
 history:'<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/>',
 menu:'<path d="M4 7h16M4 12h16M4 17h16"/>',
 add:'<path d="M12 5v14M5 12h14"/>',
 reopen:'<path d="M9 14L4 9l5-5"/><path d="M20 20v-7a4 4 0 0 0-4-4H4"/>',
 full:'<path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3"/>',
 notes:'<path d="M5 4h14v16H5z"/><path d="M9 9h6M9 13h6M9 17h4"/>',
 palette:'<circle cx="12" cy="12" r="8"/><circle cx="9.5" cy="9.5" r="1"/><circle cx="14.5" cy="9.5" r="1"/><circle cx="9.5" cy="14.5" r="1"/>',
 key:'<circle cx="8" cy="15" r="4"/><path d="M10.85 12.15L19 4m-3 3l2 2m-4.5-0.5l2 2"/>',
 private:'<path d="M4 12h16M7 12l2-8h6l2 8M10 17h4"/><circle cx="7" cy="17" r="3"/><circle cx="17" cy="17" r="3"/>',
 search:'<circle cx="10" cy="10" r="6"/><path d="m15 15 6 6"/>',
 bug:'<rect x="6" y="6" width="12" height="15" rx="6"/><path d="M9 6 7 3m8 3 2-3M3 9l3 2m12 0 3-2M3 15h3m12 0h3M3 21l4-3m10 0 4 3"/>',
 spark:'<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>',
 tabs:'<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18M9 5v5"/>',
 kbd:'<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10h.01M11 10h.01M15 10h.01M8 14h8"/>',
 settings:'<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
 quit:'<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="M16 17l5-5-5-5"/><path d="M21 12H9"/>'
};
const svgIcon=k=>`<svg viewBox="0 0 24 24" aria-hidden="true">${svgPaths[k]||''}</svg>`;
const fluentMap={back:'&#xe72b;',forward:'&#xe72a;',reload:'&#xe72c;',stop:'&#xe711;',home:'&#xe80f;',shield:'&#xe83d;',downloads:'&#xe896;',favorites:'&#xe728;',history:'&#xe81c;',menu:'&#xe700;',add:'&#xe710;'};
function applyIcons(loading,saved){
 const pack=prefs.icon_pack??1;
 body.dataset.icons=pack;
 const setBtn=(act,key)=>{const el=$('[data-act="'+act+'"]:not(.brand)');if(el)el.innerHTML=pack===0?fluentMap[key]:svgIcon(key)};
 for(const k of ['back','forward','home','shield','downloads','favorites','history','menu','add'])setBtn(k,k);
 setBtn('reload',loading?'stop':'reload');
 const star=action('bookmark');
 if(star)star.innerHTML=pack===0?(saved?'&#xe735;':'&#xe734;'):svgIcon('bookmark');
}
function inkFor(hex){
 const ac=/^#[0-9a-f]{6}$/i.test(hex||'')?hex:'#C0CCDE';
 const [r,g,b]=ac.slice(1).match(/../g).map(v=>parseInt(v,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);
 return [ac,.2126*r+.7152*g+.0722*b>.18?'#141620':'#ffffff'];
}
function theme(){
 body.dataset.theme=prefs.theme;body.dataset.wall=prefs.wallpaper;body.dataset.pos=prefs.search_pos??2;body.dataset.clockPos=prefs.clock_pos??2;body.dataset.icons=prefs.icon_pack??1;
 body.classList.toggle('off',!prefs.transitions||!prefs.motion);
 const [ac,ink]=inkFor(prefs.accent);
 body.style.setProperty('--accent',ac);
 body.style.setProperty('--ink',ink);
}
let lastFit='';
new ResizeObserver(()=>fit()).observe(strip);
function fit(){
 if(prefs.sidebar){strip.classList.remove('narrow');return}
 strip.classList.toggle('narrow',strip.clientWidth/Math.max(1,strip.childElementCount)<85);
 $('#strip .active')?.scrollIntoView({block:'nearest',inline:'nearest'});
}
function drawTabs(){
 if(!state.tabs)return;
 const alive=new Set(state.tabs.map(t=>t.id));
 for(let [id] of drafts)if(!alive.has(id))drafts.delete(id);
 for(let [id] of icons)if(!alive.has(id))icons.delete(id);
 for(const el of [...strip.children])if(!alive.has(+el.dataset.id))el.remove();
 for(let i=0;i<state.tabs.length;i++){
   const t=state.tabs[i];
   let x=$('#t'+t.id);
   if(!x){
     x=document.createElement('div');x.id='t'+t.id;x.className='tab';x.dataset.id=t.id;x.setAttribute('role','tab');x.draggable=true;
     x.ondragstart=e=>{e.dataTransfer.setData('text/plain',String(t.id));e.dataTransfer.effectAllowed='move'};
     x.ondragover=e=>{e.preventDefault();x.classList.add('drag-over')};
     x.ondragleave=()=>x.classList.remove('drag-over');
     x.ondrop=e=>{e.preventDefault();x.classList.remove('drag-over');const srcId=+e.dataTransfer.getData('text/plain');if(srcId)send('reorder','',srcId,{target:+x.dataset.id})};
   }
   if(strip.children[i]!==x)strip.insertBefore(x,strip.children[i]||null);
   x.classList.toggle('active',t.id===state.id);x.setAttribute('aria-selected',t.id===state.id);
   x.classList.toggle('pinned',!!t.pinned);x.classList.toggle('discarded',!!t.discarded&&prefs.rings!==false);
   x.title=t.title+(t.discarded?' · Memory saved':'');
   const raw=icons.get(t.id);const rawIc=typeof raw==='string'&&/^(https?:\/\/|data:image\/(?:png|jpeg|gif|webp|x-icon);base64,|[a-z0-9+/]+=*$)/i.test(raw)?raw:'';
   const h=t.url?hostOf(t.url):'';
   const icSrc=rawIc?(/^(https?:|data:)/i.test(rawIc)?rawIc:`data:image/png;base64,${rawIc}`):(h&&h.includes('.')?favUrl(h,32):'');
   const icon=t.failed?glyph('e7ba'):t.loading?'<i class="spin">&#xe895;</i>':t.asleep?glyph('e708'):t.title==='New tab'?logo:icSrc?`<img class="fav" alt="" referrerpolicy="no-referrer" src="${esc(icSrc)}">`:glyph('e774');
   const aud=(t.audio||t.mute)&&!t.pinned?`<button class="tab-audio${t.mute?' muted':''}" data-mute="${t.id}" title="${t.mute?'Unmute tab':'Mute tab'}">${t.mute?'&#xe74f;':'&#xe767;'}</button>`:'';
   let html=icon+`<span>${esc(t.title)}</span>`+aud+(t.pinned?'':`<button title="Close tab">&#xe711;</button>`);
   if(x.html!==html){x.innerHTML=html;x.html=html;bindFavFallback(x,h)}
 }
 const signature=[state.id,prefs.sidebar,state.tabs.map(t=>t.id).join(',')].join(':');
 if(signature!==lastFit){lastFit=signature;fit()}
}
function drawBmBar(){
 const bar=$('#bmbar');
 if(!bar)return;
 const on=!!prefs.bookmarks_bar;
 body.classList.toggle('bm-on',on);
 bar.hidden=!on;
 if(!on)return;
 const list=state.bookmarks||[];
 bar.innerHTML=list.length?list.map((l,i)=>`<button data-bm="${i}" title="${esc(l.url)}"><i>&#xe728;</i><span>${esc(l.title||hostOf(l.url))}</span></button>`).join(''):`<span style="font-size:12px;color:var(--muted);padding:0 6px">Press Ctrl+D to add bookmarks to this bar.</span>`;
 bar.querySelectorAll('[data-bm]').forEach(b=>{
   b.onclick=()=>{const l=list[+b.dataset.bm];if(l)send('go',l.url)};
   b.onmousedown=e=>{if(e.button===1){e.preventDefault();const l=list[+b.dataset.bm];if(l)send('new',l.url)}};
 });
}
let zenMounted=false;
function syncZenLayout(){
 if(isPopup)return;
 const on=!!prefs.sidebar;
 body.classList.toggle('zen-mode',on);
 body.classList.toggle('zen-compact',on&&!!prefs.sidebar_compact);
 const rail=$('#zrail'),zt=$('#zenToggle'),ztn=$('#ztopNav'),zdl=$('#zdragL'),ztu=$('#ztopUrl'),ztr=$('#ztopRight');
 if(zt)zt.hidden=!on;
 if(rail)rail.hidden=!on;
 if(ztn)ztn.hidden=!on;
 if(zdl)zdl.hidden=!on;
 if(ztu)ztu.hidden=!on;
 if(ztr)ztr.hidden=!on;
 if(on&&!zenMounted){
   zenMounted=true;
   const znew=$('#znew'),ztabs=$('#ztabs'),zfoot=$('#zfoot'),nav=$('nav');
   for(const k of ['back','forward','reload','home']){const b=nav.querySelector('[data-act="'+k+'"]');if(b)ztn.appendChild(b)}
   ztu.appendChild($('#pill'));
   const mb=nav.querySelector('[data-act="menu"]');if(mb)ztr.appendChild(mb);
   const addBtn=$('#caption [data-act="add"]');if(addBtn)znew.appendChild(addBtn);
   ztabs.appendChild(strip);
   for(const k of ['shield','downloads','favorites','history']){const b=nav.querySelector('[data-act="'+k+'"]');if(b)zfoot.appendChild(b)}
 }else if(!on&&zenMounted){
   zenMounted=false;
   const cap=$('#caption'),drag=$('#drag'),nav=$('nav'),zfoot=$('#zfoot');
   cap.insertBefore(strip,drag);
   const addBtn=$('#znew [data-act="add"]');if(addBtn)cap.insertBefore(addBtn,drag);
   for(const k of ['back','forward','reload','home']){const b=ztn.querySelector('[data-act="'+k+'"]');if(b)nav.appendChild(b)}
   nav.appendChild($('#pill'));
   for(const k of ['shield','downloads','favorites','history']){const b=zfoot.querySelector('[data-act="'+k+'"]');if(b)nav.appendChild(b)}
   const mb=ztr.querySelector('[data-act="menu"]');if(mb)nav.appendChild(mb);
 }
}
function drawSidebarHistory(){
 const box=$('#zhist');
 if(!box||!prefs.sidebar)return;
 const list=(state.recent_history||[]).slice(0,5);
 if(!list.length){box.innerHTML='';return}
 box.innerHTML=`<div class="zh-head"><span>History</span><button data-act="history" title="Open full history   Ctrl+H">All</button></div>`+list.map((l,i)=>{
   const h=hostOf(l.url);
   return `<button class="zh-item" data-zh="${i}" title="${esc(l.title||h)}\n${esc(l.url)}">${brand(h)}<span>${esc(l.title||h)}</span></button>`;
 }).join('');
 box.querySelectorAll('[data-zh]').forEach(b=>{
   const l=list[+b.dataset.zh];
   b.onclick=()=>{if(l)send('go',l.url)};
   b.onmousedown=e=>{if(e.button===1&&l){e.preventDefault();send('new',l.url)}};
 });
 bindFavFallback(box,'');
}
const knownColors={'youtube.com':'#FF243C','discord.com':'#7985FF','mail.google.com':'#EA4335','google.com':'#4285F4','github.com':'#9aa6b8','twitch.tv':'#9146FF','spotify.com':'#1DB954','reddit.com':'#FF4500','x.com':'#1DA1F2','twitter.com':'#1DA1F2','telegram.org':'#26A5E4','web.telegram.org':'#26A5E4','netflix.com':'#E50914','steam':'#1B8AE6'};
const favColors=new Map();
function sampleFavColor(img,host,tile){
 if(!host||favColors.has(host))return;
 const run=()=>{
   try{
     const c=document.createElement('canvas');c.width=16;c.height=16;
     const ctx=c.getContext('2d',{willReadFrequently:true});
     ctx.drawImage(img,0,0,16,16);
     const d=ctx.getImageData(0,0,16,16).data;
     const buckets=new Map();
     for(let i=0;i<d.length;i+=4){
       const a=d[i+3];if(a<140)continue;
       const r=d[i],g=d[i+1],b=d[i+2];
       const max=Math.max(r,g,b),min=Math.min(r,g,b),sat=max?(max-min)/max:0;
       if(max<28||min>235)continue;
       const w=1+sat*4;
       const k=((r>>5)<<10)|((g>>5)<<5)|(b>>5);
       const prev=buckets.get(k)||[0,0,0,0];
       prev[0]+=w;prev[1]+=r*w;prev[2]+=g*w;prev[3]+=b*w;
       buckets.set(k,prev);
     }
     let best=null;
     for(const v of buckets.values())if(!best||v[0]>best[0])best=v;
     if(best&&best[0]>0){
       const hex='#'+[best[1]/best[0],best[2]/best[0],best[3]/best[0]].map(n=>Math.round(n).toString(16).padStart(2,'0')).join('');
       favColors.set(host,hex);
       if(tile)tile.style.setProperty('--ess-c',hex);
     }
   }catch{}
 };
 if(img.complete&&img.naturalWidth)run();
 else img.addEventListener('load',run,{once:true});
}
function drawEssentials(){
 const box=$('#zessentials');
 if(!box||!prefs.sidebar)return;
 const list=state.essentials||[];
 const curHost=state.url?hostOf(state.url):'';
 box.innerHTML=list.map((l,i)=>{
   const h=hostOf(l.url);
   const isAct=curHost&&curHost===h;
   const col=knownColors[h]||favColors.get(h)||'';
   const st=col?` style="--ess-c:${col}"`:'';
   return `<button class="ess-tile${isAct?' active':''}" data-ess="${i}" data-host="${esc(h)}"${st} title="${esc(l.title||h)} (${esc(l.url)})\nRight-click to remove">${brand(h,64)}</button>`;
 }).join('');
 bindFavFallback(box,'');
 box.querySelectorAll('[data-ess]').forEach(b=>{
   const l=list[+b.dataset.ess];
   const h=b.dataset.host||'';
   const img=b.querySelector('img.fav');
   if(img&&h&&!knownColors[h]){img.crossOrigin='anonymous';sampleFavColor(img,h,b)}
   b.onclick=()=>{
     if(!l)return;
     const open=(state.tabs||[]).find(t=>t.url&&hostOf(t.url)===h);
     if(open)send('tab','select',open.id);
     else send('go',l.url);
   };
   b.onmousedown=e=>{if(e.button===1&&l){e.preventDefault();send('new',l.url)}};
   b.oncontextmenu=e=>{e.preventDefault();if(l)send('essential',l.url,0,{remove:true})};
 });
}
function render(s){
 const old=state;state=s;prefs=s.prefs;theme();
 syncZenLayout();
 drawEssentials();
 drawSidebarHistory();
 const active=s.tabs.find(t=>t.id===s.id);
 if(!active)return;
 const home=!s.url;
 body.classList.toggle('has-url',!home);
 body.classList.toggle('full',s.full);body.classList.toggle('finding',!!s.find);
 elFindbar.hidden=!s.find;
 drawBmBar();
 elIncog.hidden=!s.incognito;
 elStart.hidden=!home;elError.hidden=!active.failed||home;
 if(old.id!==s.id||document.activeElement!==addr||old.url!==s.url){addr.value=s.url;addr.scrollLeft=0}
 const badge=elPillBadge;
 if(badge){
   if(!s.url){badge.innerHTML='&#xe721;';badge.className='';badge.title=''}
   else{
     try{
       const u=new URL(s.url);
       if(u.protocol==='https:'){
         badge.innerHTML='&#xe72e;';
         badge.className=u.port?'sec-warn':'sec-ok';
         badge.title=(u.port?'HTTPS on custom port · ':'Secure connection (HTTPS) · ')+u.host;
       }else{
         badge.innerHTML='&#xe7ba;';badge.className='sec-warn';
         badge.title='Not secure (HTTP) · '+u.host;
       }
     }catch{badge.innerHTML='&#xe721;';badge.className='';badge.title=''}
   }
 }
 if(old.id!==s.id||old.url!==s.url){
    if(home){query.value=drafts.get(s.id)||'';if(motionEnabled())elStart.animate([{opacity:.72},{opacity:1}],{duration:160,easing:'ease-out'})}
    else{drafts.delete(s.id);query.value=''}
 }
 action('back').disabled=!s.back;action('forward').disabled=!s.forward;
 action('max').innerHTML=s.max?'&#xe923;':'&#xe922;';
 const star=action('bookmark');star.disabled=home;star.classList.toggle('saved',s.saved);
 applyIcons(active.loading,s.saved);
 const dlBtn=$('[data-act="downloads"]');
 if(dlBtn){
   dlBtn.classList.toggle('dl-active',!!s.downloading);
   let ring=dlBtn.querySelector('.dl-ring');
   if(s.downloading){
     if(!ring){
       ring=document.createElementNS('http://www.w3.org/2000/svg','svg');
       ring.setAttribute('viewBox','0 0 32 32');ring.setAttribute('class','dl-ring');
       ring.innerHTML='<circle class="bg" cx="16" cy="16" r="13"/><circle class="fg" cx="16" cy="16" r="13" stroke-dasharray="81.68" stroke-dashoffset="81.68"/>';
       dlBtn.appendChild(ring);
     }
     const pct=Math.max(4,Math.min(100,s.dl_pct||0));
     ring.querySelector('.fg').setAttribute('stroke-dashoffset',String(81.68*(1-pct/100)));
   }else if(ring){ring.remove()}
   if((s.dl_done||0)>(old.dl_done||0)){
     dlBtn.classList.remove('dl-pulse');void dlBtn.offsetWidth;dlBtn.classList.add('dl-pulse','dl-unread');
     clearTimeout(dlBtn._pt);dlBtn._pt=setTimeout(()=>dlBtn.classList.remove('dl-pulse'),1300);
   }
 }
 drawTabs();
 const key=JSON.stringify([prefs.theme,prefs.engine,s.shortcuts]);
 if(key!==quickKey){
    quickKey=key;elEngine.innerHTML=engineIcon(prefs.engine)+glyph('e70d');
    elEngine.title=engines[prefs.engine]+' · Choose search engine';
    query.placeholder='Search with '+engines[prefs.engine]+' or enter a web address';
    elQuick.style.setProperty('--links',s.shortcuts.length+1);
    elQuick.innerHTML=[...s.shortcuts,null].map((l,i)=>`<button data-link="${i}" title="${esc(l?.url||'Manage shortcuts')}"><div class="tile">${l?brand(hostOf(l.url),64):glyph('e710')}</div><span>${esc(l?.title||(i<6?'Add':'Edit'))}</span></button>`).join('');
    bindFavFallback(elQuick,'');
 }
 elClock.hidden=!prefs.clock;
 if(panel==='settings'&&category===0&&old.prefs?.custom!==prefs.custom)page();
 const sk=`${prefs.wallpaper}|${prefs.custom||''}|${customStamp}|${prefs.weather?1:0}|${prefs.character?1:0}|${!s.url&&!s.min?1:0}`;
 if(sk!==sceneKey){sceneKey=sk;scene()}
}
// Start on a visible CEF frame. Resizing the reused popup can take a frame.
let entrance, slide, shownCategory=-1;
function stopSettingsMotion(){
 entrance?.cancel();slide?.cancel();
 entrance=slide=null;
}
const reducedMotion=matchMedia('(prefers-reduced-motion: reduce)');
function motionEnabled(){return !reducedMotion.matches && prefs.motion && prefs.transitions}
function revealSettings(){
 stopSettingsMotion();
 if(!motionEnabled())return;
 const sheet=$('#settings');
 const anim=sheet.animate([
   {opacity:.08,transform:'translateY(22px)'},
   {opacity:1,transform:'none'}
 ],{duration:335,easing:'cubic-bezier(.22,.65,.25,1)'});
 entrance=anim;
 anim.pause();
 requestAnimationFrame(()=>requestAnimationFrame(()=>{
   if(entrance!==anim)return;
   if(sheet.hidden||!motionEnabled())anim.cancel();
   else anim.play();
 }));
}
function transitionCategory(){
 const from=shownCategory;
 shownCategory=category;
 slide?.cancel();
 if(!motionEnabled()||from===category||from<0||category<0)return;
 slide=$('#settings article').animate([
   {opacity:.12,transform:'translateX('+(category>from?24:-24)+'px)'},
   {opacity:1,transform:'none'}
 ],{duration:280,easing:'cubic-bezier(.22,.65,.25,1)'});
 const selected=$('#sections .chosen');
 if(selected)selected.animate([{opacity:.5,transform:'translateX(-5px)'},{opacity:1,transform:'none'}],{duration:210,easing:'ease-out'});
}

function clock(){
 let d=new Date();elClockTime.textContent=d.toTimeString().slice(0,5);elClockDate.textContent=d.toLocaleDateString('en-US',{weekday:'long',month:'long',day:'numeric'})
}
if(!isPopup)(function tick(){clock();setTimeout(tick,60020-Date.now()%60000)})();
const canvas=$('#motion'),g=canvas.getContext('2d'),flakes=Array.from({length:86},()=>[Math.random(),Math.random(),Math.random()]);
const points=Array.from({length:160},()=>[Math.random()*Math.PI*2,Math.random()-.5,Math.random(),Math.random()]);
const wrapMod=(n,size)=>((n%size)+size)%size;
function atmosphere(w,h,kind){
 g.save();
 const count=kind===1?160:kind===2?34:56;
 if(kind===3){
  for(let i=0;i<6;i++){
   const cx=w*(.5+.55*Math.sin(time*.12+i*2.1));
   const cy=h*(.3+.11*i+.05*Math.cos(time*.24+i));
   g.save();g.translate(cx,cy);g.scale(w*.55,h*.22);
   const fog=g.createRadialGradient(0,0,0,0,0,1);
   fog.addColorStop(0,'#f6faff88');fog.addColorStop(1,'#f6faff00');
   g.fillStyle=fog;g.fillRect(-1,-1,2,2);g.restore()
  }
  g.strokeStyle='#333b48';g.lineWidth=1.3;g.lineCap='round';
  for(let i=0;i<7;i++){
   const bx=wrapMod(time*19-i*21+w*.33,w*.63+140)-60;
   const by=h*(.29+.015*Math.sin(time+i))+(i%2?1:-1)*i*6;
   const wing=4*Math.sin(time*5+i*2);
   g.globalAlpha=.63*(1-i*.07)*Math.max(0,Math.min(1,(w*.52-bx)/90));
   g.beginPath();g.moveTo(bx-7,by-wing);g.quadraticCurveTo(bx-2,by-3,bx,by);g.quadraticCurveTo(bx+2,by-3,bx+7,by-wing);g.stroke()
  }
 }
 for(let i=0;i<count;i++){
  const [a,b,c,f]=points[i],speed=12+f*32;
  const px=wrapMod(w*c+Math.sin(a+time*.72)*14+time*(kind===2?14:6),w);
  const py=wrapMod(h*(b+.5)+time*speed*(kind===1?1:.44),h);
  const opacity=Math.max(0,Math.min(1,(h-py)/70,py/65,(w*.88-px)/100));
  if(!opacity)continue;
  g.globalAlpha=opacity*(.32+.5*f);
  if(kind===2){
   g.save();g.translate(px,py);g.rotate(time*.8+a);g.scale(.45+f,.4+.55*Math.sin(time+a));
   g.fillStyle=i%3?'#606675':'#b77784';
   g.beginPath();g.moveTo(-6,0);g.bezierCurveTo(-1,-5,5,-4,7,0);g.quadraticCurveTo(0,6,-6,0);g.fill()
  }else{
   g.fillStyle=kind===1&&i%6===0?'#ff9473':'white';
   if(kind===1&&i%6===0){g.shadowBlur=9;g.shadowColor='#ff3b12'}
   g.beginPath();g.arc(px,py,.45+f*f*2.3,0,7);g.fill();g.shadowBlur=0
  }
  if(kind===2)g.restore()
 }
 g.restore()
}
let frameTimer=0;
reducedMotion.onchange=()=>{if(!isPopup&&ready)scene()};
function scene(){
 clearTimeout(frameTimer);cancelAnimationFrame(frameId);
 const visible=!state.url&&!state.min;
 if(!visible){if(sky.hasAttribute('src'))sky.removeAttribute('src');if(canvas.width>1){canvas.width=1;canvas.height=1}return}
 let src=wall(prefs.wallpaper);
 if(!src){
   if(sky.hasAttribute('src'))sky.removeAttribute('src');
   sky.style.visibility='hidden';
 }else{
   if(sky.getAttribute('src')!==src){sky.src=src;return}
   if(!sky.naturalWidth)return;
   sky.style.visibility='visible';
 }
 const w=sky.clientWidth||elScene.clientWidth,h=sky.clientHeight||elScene.clientHeight;
 if(!w||!h)return;
 if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h}
 g.clearRect(0,0,w,h);
 paused=false;
 const gif=prefs.wallpaper===4&&prefs.custom==='gif';
 if(gif&&(!prefs.character||reducedMotion.matches)){
    const scale=Math.max(w/sky.naturalWidth,h/sky.naturalHeight);
    const width=scale*sky.naturalWidth,height=scale*sky.naturalHeight;
    g.drawImage(sky,(w-width)/2,(h-height)/2,width,height);
    sky.style.visibility='hidden'
 }
 if(!reducedMotion.matches&&(prefs.weather||prefs.character&&prefs.wallpaper===0)){lastTime=performance.now();frameId=requestAnimationFrame(frame)}
}
sky.onload=scene;
function frame(t){
 frameTimer=setTimeout(()=>{frameId=requestAnimationFrame(frame)},Math.max(0,29-(performance.now()-t)));
 const dt=Math.min(80,Math.max(0,t-lastTime));
 lastTime=t;
 time+=dt/1000;
 const w=canvas.width,h=canvas.height,mist=prefs.wallpaper===0;
 if(prefs.wallpaper===4&&prefs.custom==='gif'&&!prefs.character){if(!prefs.weather)return;g.drawImage(sky,0,0,w,h)}
 else g.clearRect(0,0,w,h);
 if(prefs.wallpaper>=1&&prefs.wallpaper<=3){if(prefs.weather)atmosphere(w,h,prefs.wallpaper);return}
 if(prefs.character&&mist&&sky.naturalWidth){
    let width=sky.naturalWidth,height=sky.naturalHeight,scale=Math.max(w/width,h/height);
    g.save();g.translate((w-width*scale)*.2,(h-height*scale)*.16);g.scale(scale,scale);
    const colors={pencil:'#151518c7',hairShade:'#74757b80'};
    for(let [color,x,y,x1,y1,x2,y2,x3,y3,b,s,p] of curves){
        if(x>=700)continue;
        let wind=s*(Math.sin(time*1.4+p)+.23*Math.sin(time*3.1+p));
        g.beginPath();g.moveTo(x,y);
        g.bezierCurveTo(x1,y1,x2+wind,y2,x3+wind,y3);
        g.bezierCurveTo(x2+wind,y2+b,x1,y1+b,x,y);
        g.fillStyle=colors[color]||'#151518c7';g.fill()
    }
    let u=Math.max(0,1-Math.abs((time%5.3)-3.5)/.135);
    g.save();g.translate(293,170);g.rotate(-.49);g.scale(1,.5);let halo=g.createRadialGradient(0,0,0,0,0,98);
    halo.addColorStop(0,'#eef6ff44');halo.addColorStop(1,'#eef6ff00');g.globalAlpha=.55+.25*Math.sin(time*1.3);g.fillStyle=halo;g.fillRect(-100,-100,200,200);g.restore();
    for(let i=0;i<5;i++){let x=55+i*34,y=719+Math.sin(i*.68)*50,wind=10*Math.sin(time*1.4-i*.3);
      g.beginPath();g.moveTo(x+96,622+i*9);g.bezierCurveTo(x+55,669+i*6,x+46,y+wind-10,x-8,y+wind);g.bezierCurveTo(x+3,y+wind+2,x+44,y-6,x+69,y-38);g.strokeStyle='#111214c0';g.lineWidth=1;g.stroke()}
    if(u>0){
     g.globalAlpha=Math.min(1,u*4);g.beginPath();
     g.moveTo(329,330);g.bezierCurveTo(337,319,351,320,363,325);g.lineTo(355,328+27*u);g.quadraticCurveTo(346,321+41*u,331,335+20*u);
     g.fillStyle='#74767b';g.fill();g.beginPath();
     g.moveTo(329,335+15*u);g.bezierCurveTo(341,323+35*u,352,323+31*u,361,329+17*u);
     g.lineWidth=2.75;g.strokeStyle='#17101d';g.stroke()
    }
    g.restore()
 }
 if(prefs.weather){
    g.save();g.fillStyle=prefs.theme>=2?'#4a5568':'white';
    if(mist){
      const alphas=[.22,.36,.52];
      for(let bkt=0;bkt<3;bkt++){
        g.globalAlpha=alphas[bkt];
        g.beginPath();
        for(let i=bkt;i<flakes.length;i+=3){
          const [a,b,c]=flakes[i];
          const x=a*w+Math.sin(time*.55+b*88)*14,y=(b*h+time*(18+c*24))%h,r=.55+c*1.15;
          g.moveTo(x+r,y);g.arc(x,y,r,0,6.2832);
        }
        g.fill();
      }
    }else{
      for(const [a,b,c] of flakes){
        g.beginPath();g.globalAlpha=.12+.14*Math.sin(c*200+time);
        g.arc(a*w,b*h,.55+c*1.15,0,6.2832);g.fill()
      }
    }
    g.restore()
 }
}
window.onresize=()=>{fit();if(ready)scene()};

const sections=['Appearance','Home','Animations','Tabs & Memory','Passwords','Privacy & Security','Shortcuts'];
const secIcons=['palette','home','spark','tabs','key','shield','kbd'];
const secSubs=[
  'Themes, toolbar icon style, accent color, and start page scenes.',
  'Search engine, start page search alignment, clock, and shortcuts.',
  'Control motion, live wallpaper effects, and interface transitions.',
  'Session restore, system tray behavior, and Memory Saver.',
  'Local DPAPI-encrypted password vault protected by Windows Hello.',
  'Profile encryption, HTTPS-Only, AdBlock, trackers, and permissions.',
  'Global keyboard shortcuts that work in both the UI and web pages.'
];
// Extra search words for controls whose visible labels use different terminology.
const settingAliases={
 sidebar:'navigation vertical horizontal tabs layout',theme:'black white',wallpaper:'wallpaper background image jpg',
 clock_pos:'time date',weather:'weather',saver:'performance sleep discard freeze minutes never',
 preload:'speed',hello_lock:'pin',encrypt_profile:'dpapi',https_only:'ssl',hotkeys:'keys hotkeys'
};
const searchText=t=>t.toLowerCase().replace(/\s*\+\s*/g,"+").replace(/[^\p{L}\p{N}#+]+/gu,' ').trim();
function searchSettings(query){
 const words=searchText(query).split(' ').filter(Boolean);
 const has=text=>words.length>0&&words.every(w=>text.includes(w));
 return sections.map((name,i)=>{
   const section=searchText(name);
   if(!query||has(section))return {all:true,score:section===searchText(query)?4:2};
   if(i===4)return has(section+' manager vault logins credentials windows hello pin unlock lock generator dpapi import csv add saved passwords username email fill copy edit')?{all:true,score:1}:null;
   // Inert templates reuse the actual labels without loading assets or binding controls.
   const template=document.createElement('template');
   renderOptions(i,template,true);
   let score=0;
   const cards=Array.from(template.content.children,card=>{
     const title=searchText(card.querySelector('h3')?.textContent||'');
     const keys=new Set(Array.from(card.querySelectorAll('[data-pref]'),b=>b.dataset.pref));
     if(card.querySelector('[data-hk]'))keys.add('hotkeys');
     const extra=Array.from(keys,k=>settingAliases[k]||'').join(' ')+(card.querySelector('#siteInput')?' exceptions whitelist':'');
     const labels=Array.from(card.querySelectorAll('[aria-label],button[title]'),b=>b.getAttribute('aria-label')||b.title);
     const text=searchText([name,...Array.from(card.childNodes,n=>n.textContent),...labels,extra].join(' '));
     if(!has(text))return null;
     score=Math.max(score,has(title)?3:1);
     const rows=Array.from(card.querySelectorAll('.row,.clr-item'),row=>has(searchText(name+' '+title+' '+Array.from(row.childNodes,n=>n.textContent).join(' '))));
     return {rows:!has(section+' '+title)&&rows.some(Boolean)?rows:null};
   });
   return score?{cards,score}:null;
 });
}
const bindList=[
      ['add','New tab','Ctrl+T'],
      ['incognito','New Incognito window','Ctrl+Shift+N'],
      ['close','Close tab','Ctrl+W'],
      ['reopen','Reopen closed tab','Ctrl+Shift+T'],
      ['find','Find in page','Ctrl+F'],
      ['next','Next tab','Ctrl+Tab'],
      ['prev','Previous tab','Ctrl+Shift+Tab'],
      ['address','Address bar','Ctrl+L'],
      ['history','History','Ctrl+H'],
      ['downloads','Downloads','Ctrl+J'],
      ['bookmark','Bookmark this page','Ctrl+D'],
      ['favorites','Bookmarks','Ctrl+Shift+O'],
      ['bookmarks_bar','Toggle bookmarks bar','Ctrl+Shift+B'],
      ['tabs_search','Search open tabs','Ctrl+Shift+A'],
      ['sidebar_compact','Collapse / expand sidebar','Ctrl+Alt+S'],
      ['reload','Reload','Ctrl+R'],
      ['hard','Reload without cache','Ctrl+Shift+R'],
      ['back','Back','Alt+Left'],
      ['forward','Forward','Alt+Right'],
      ['home','Home','Alt+Home'],
      ['full','Full screen','F11'],
      ['settings','Settings','Ctrl+,']
    ];
const palette=['#C0CCDE','#AC9AFF','#F3A1C2','#FF976F','#F3C65F','#69CEAE','#6DB5FF'];
const html=(el,txt)=>{el.innerHTML=txt};
const card=(title,items)=>`<div class="card">${title?'<h3>'+title+'</h3>':''}${items}</div>`;
const opt=(k,label,primary=false)=>`<button class="${primary?'primary':'option'}" data-act="${k}">${esc(label)}</button>`;
const choices=(k,labels,vals=[0,1,2])=>`<div class="choices">${labels.map((l,i)=>`<button class="choice ${prefs[k]===vals[i]?'selected':''}" data-pref="${k}" data-val="${vals[i]}">${l}</button>`).join('')}</div>`;
const toggle=(k,l)=>`<div class="row">${l}<button class="toggle ${prefs[k]?'chosen':''}" data-pref="${k}" role="switch" aria-checked="${prefs[k]}" aria-label="${l}"></button></div>`;
const info=t=>'<p>'+esc(t)+'</p>';
function genPassword(){
 const chars='ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*-_';
 const lim=Math.floor(0x100000000/chars.length)*chars.length;
 const buf=new Uint32Array(32);
 let out='';
 while(out.length<18){
   crypto.getRandomValues(buf);
   for(let i=0;i<buf.length&&out.length<18;i++)if(buf[i]<lim)out+=chars[buf[i]%chars.length];
 }
 return out;
}
function set(k,v){
 prefs={...prefs,[k]:v};theme();send('options',prefs);
 if(!motionEnabled())stopSettingsMotion();
 if(panel==='settings'){
   const control=$('#options .toggle[data-pref="'+k+'"]');
   if(control&&typeof v==='boolean'){
     control.classList.toggle('chosen',v);
     control.setAttribute('aria-checked',String(v));
   }else page(false);
 }
}
function page(transition=true,rank=false){
 hkRecording=null;
 const needle=$('#filter').value.trim().toLowerCase();
 const matches=searchSettings(needle);
 if(rank&&needle){
   const best=Math.max(...matches.map(m=>m?.score||0));
   category=matches.findIndex(m=>m?.score===best);
 }else if(!matches[category])category=matches.findIndex(Boolean);
 $('#sections').innerHTML=sections.map((s,i)=>matches[i]?`<button class="${category===i?'chosen':''}" data-page="${i}">${svgIcon(secIcons[i])}<span>${s}</span></button>`:'').join('');
 const box=$('#options');$('h2').textContent=sections[category]||'No matching settings';
 const sub=$('.subhead');
 sub.textContent=secSubs[category]||'';
 if(transition)$('article').scrollTop=0;
 renderOptions(category,box);
 const result=matches[category];
 if(result?.cards){
   Array.from(box.children).forEach((card,i)=>{
     const hit=result.cards[i];
     card.hidden=!hit;
     if(hit?.rows)card.querySelectorAll('.row,.clr-item').forEach((row,j)=>row.hidden=!hit.rows[j]);
   });
 }
 if(category!==4&& (vaultEditing||vaultShown.size))clearSecrets();
 if(transition)transitionCategory();else shownCategory=category;
}
function renderOptions(category,box,indexing=false){
 if(category===0){
    const themes=[
      ['Graphite','Dark','#1e2027','#4d5364'],
      ['Obsidian','Dark','#07080b','#2e323d'],
      ['Cloud','Light','#f5f7fb','#b8c2d6'],
      ['Alabaster','Light','#f4f0e8','#c9beae']
    ];
    const wallGrads=[
      '',
      'linear-gradient(135deg,#1f2940,#080a10)',
      'linear-gradient(135deg,#ffffff,#cfd9ec)',
      'linear-gradient(135deg,#fffdf8,#dfd2be)',
      ''
    ];
    const pick=(k,i)=>prefs[k]===i?' picked':'';
    box.innerHTML=
    card('Navigation layout',
      choices('sidebar',['Top Bar','Zen Sidebar'],[false,true])+
      info('Switch between the classic minimal top bar and the Zen-style vertical sidebar.'))+
    card('Browser theme (2 Dark · 2 Light)','<div class="theme-grid">'+themes.map(([name,kind,m,b],i)=>`<button class="choice theme${pick('theme',i)}" data-pref="theme" data-val="${i}"><div class="mini" style="--mini:${m};--bar:${b}"></div><div class="theme-foot"><span>${name}</span><em>${kind}</em></div></button>`).join('')+'</div>')+
    card('Toolbar icons',choices('icon_pack',['Fluent','Minimal Line','Soft Bold'],[0,1,2])+toggle('bookmarks_bar','Show bookmarks bar (Ctrl+Shift+B)')+info('Changes the icon style on the top bar immediately.'))+
    card('Accent color','<div class="choices">'+palette.map(c=>`<button class="color${pick('accent',c)}" style="background:${c}" title="${c}" data-pref="accent" data-val="${c}"></button>`).join('')+`<div id="hex"><input value="${prefs.accent}" maxlength="7" aria-label="Hex color"><button id="hexApply" title="Apply color">&#xe73e;</button></div></div>`)+
    card('','<div class="row" style="margin:-6px 0 10px"><h3>New tab scenes</h3>'+opt('pick','Choose file…')+'</div><div class="wall-grid">'+walls.map((n,i)=>{
      const src=wall(i);
      const inner=src?`<img alt="" src="${src}">`:glyph('e710');
      return `<button class="choice wall${pick('wallpaper',i)}" data-pref="wallpaper" data-val="${i}">${inner}<span>${n}</span></button>`;
    }).join('')+'</div>'+info('2 dark scenes (Mist, Ember) and 2 light scenes (Paper, Veil), plus Custom PNG/JPEG/GIF/WebP.'));
    if(indexing)return;
    let input=$('#hex input');
    $('#hexApply').onclick=()=>{let c=input.value.toUpperCase();if(/^#[0-9A-F]{6}$/.test(c))set('accent',c);else{input.select();input.style.color='#ff8477'}};
    input.oninput=()=>input.style.color='';
    input.onkeydown=e=>{if(e.key==='Enter')$('#hexApply').click()}
 }else if(category===1){
    const curPos=prefs.search_pos??2;
    const curClk=prefs.clock_pos??2;
    const posLabels=[['Left','p0'],['Center','p1'],['Right','p2']];
    box.innerHTML=
      card('Search bar alignment','<div class="pos-grid">'+posLabels.map(([lbl,cls],i)=>`<button class="choice pos-card${curPos===i?' picked':''}" data-pref="search_pos" data-val="${i}"><div class="pos-mini ${cls}"></div><span>${lbl}</span></button>`).join('')+'</div>'+info('Move the VESPER wordmark, search box, and shortcuts to the left, center, or right of the start page.'))+
      card('Clock position','<div class="pos-grid">'+posLabels.map(([lbl,cls],i)=>`<button class="choice pos-card${curClk===i?' picked':''}" data-pref="clock_pos" data-val="${i}"><div class="pos-mini clk ${cls}"></div><span>${lbl}</span></button>`).join('')+'</div>'+toggle('clock','Show clock and date'))+
      card('Default search engine',choices('engine',engines.map((n,i)=>engineIcon(i)+n)))+
      card('Default browser','<div class="row">Make Vesper your default Windows browser for http/https links<button class="option" id="defBrowser">Set as default</button></div>'+info('Registers Vesper in Windows Default Apps so links from Telegram, Discord, and other apps open in Vesper.'))+
      card('Shortcuts & bookmarks','<div class="choices">'+opt('links','Edit shortcuts')+opt('notes','Open notes')+`<button class="option" id="impHome">Import Chrome / Edge bookmarks</button>`+'</div><p id="impMsg"></p>');
      if(indexing)return;
      $('#defBrowser').onclick=()=>send('default_browser');
      $('#impHome').onclick=()=>send('import_bookmarks');
 }else if(category===2){
    box.innerHTML=card('',toggle('motion','Enable animations'))+card('Individual effects',toggle('character','Character and GIF playback')+toggle('weather','Snow and ambient particles')+toggle('transitions','Interface transitions'));
 }else if(category===3){
    const modes=['off','moderate','balanced','maximum'];
    const about={off:'Background tabs stay fully live.',freeze:'Freeze is unavailable in this CEF build. Choose Balanced to release memory.',moderate:'Closes the page of a tab unused for 1 hour (15 min under memory pressure). Selecting the tab reloads it.',balanced:'Closes the page of a tab unused for 30 min (5 min under memory pressure). Selecting the tab reloads it.',maximum:'Closes the page of a tab unused for 10 min (1 min under memory pressure). Selecting the tab reloads it.'};
    const list=indexing?[]:prefs.exceptions||[];
    box.innerHTML=card('',toggle('restore','Restore tabs on startup')+toggle('preload','Preload a web tab')+toggle('tray','Minimize to system tray on close')+info('Keeps one blank web tab ready on the home page. It is released after 45 seconds of inactivity.'))+
    card('Memory saver',choices('saver',['Off','Moderate','Balanced','Maximum'],modes)+info(about[prefs.saver]||about.balanced)+info('Pinned tabs, the current tab and tabs with audio, camera, microphone, screen sharing, downloads, unsent form input or a submitted form are kept.')+toggle('rings','Mark tabs whose page was closed'))+
    card('Always keep these sites active','<div id="hex" class="site"><input id="siteInput" maxlength="253" placeholder="example.com" aria-label="Site to keep active"><button id="siteAdd" title="Add site">&#xe710;</button></div><p id="warning"></p>'+(list.length?list.map(s=>`<div class="row">${esc(s)}<button class="remove" data-site="${esc(s)}" title="Remove ${esc(s)}">&#xe711;</button></div>`).join(''):info('No sites yet. Subdomains are included.')));
    if(indexing)return;
    const input=$('#siteInput'),add=()=>{if(input.value.trim())send('exception',input.value.trim())};
    $('#siteAdd').onclick=add;input.onkeydown=e=>{if(e.key==='Enter')add()};
 }else if(category===4){
    if(!vault.unlocked){
      box.innerHTML=card('',
        `<div class="vault-lock">`+
        `<div class="vault-ico">${svgIcon('key')}</div>`+
        `<h3>Password vault is locked</h3>`+
        `<p>${vault.count?vault.count+' saved credential'+(vault.count===1?'':'s')+' encrypted locally with Windows DPAPI.':'Store website logins locally encrypted with Windows DPAPI.'} Verify with Windows Hello to view or manage passwords.</p>`+
        (vault.denied?'<p style="color:var(--danger)">Windows Hello verification was cancelled.</p>':'')+
        `<button class="primary" id="vUnlock">Unlock with Windows Hello</button>`+
        `</div>`
      );
      $('#vUnlock').onclick=()=>send('vault_unlock');
    }else{
      const rows=vault.items;
      const formHtml=vaultEditing?
        `<div class="vault-form">`+
        `<input id="vSite" placeholder="Website or app (e.g. github.com)" value="${esc(vaultEditing.site||'')}">`+
        `<input id="vUser" placeholder="Username or email" value="${esc(vaultEditing.username||'')}">`+
        `<div class="vault-pass-row"><input id="vPass" type="password" autocomplete="new-password" placeholder="Password"><button class="option" type="button" id="vGen" style="flex:none;padding:0 12px">Generate</button></div>`+
        `<div class="vault-form-act"><button class="option" type="button" id="vCancel" style="flex:none">Cancel</button><button class="primary" type="button" id="vSave" style="flex:none">Save</button></div>`+
        `</div>`:'';
      const curHost=(()=>{try{return state.url?new URL(state.url).host:''}catch{return ''}})();
      const listHtml=rows.length?rows.map(it=>{
        const shown=vaultShown.has(it.id);
        const fillBtn=state.url?.startsWith('https://')&&hostOf(state.url)===hostOf(it.site.includes('://')?it.site:'https://'+it.site)?`<button data-vact="fill" data-vid="${it.id}" style="background:var(--accent);color:var(--ink);font-weight:600">Fill</button>`:'';
        return `<div class="vitem"><div class="vmeta"><b>${esc(it.site)}</b><span>${esc(it.username||'No username')}</span><code>${shown?esc(vaultShown.get(it.id)):'••••••••••••'}</code></div>`+
          `<div class="vacts">${fillBtn}<button data-vact="show" data-vid="${it.id}">${shown?'Hide':'Show'}</button><button data-vact="copy" data-vid="${it.id}">Copy</button><button data-vact="edit" data-vid="${it.id}">Edit</button><button class="del" data-vact="del" data-vid="${it.id}">Delete</button></div></div>`;
      }).join(''):info(vault.items.length?'No matching credentials.':'No saved passwords yet. Click "+ Add" to save your first login.');
      box.innerHTML=card('',
        `<div class="vault-bar"><input id="vSearch" placeholder="Search saved passwords" value="${esc(vaultFilter)}"><button class="primary" id="vAdd">${curHost?'+ Save '+esc(curHost):'+ Add'}</button><button class="option" id="vImp" style="flex:none">Import CSV</button><button class="option" id="vLock" style="flex:none">Lock</button></div>`+
        `<p id="vImpMsg" style="margin:0 0 8px"></p>`+
        formHtml+listHtml
      );
      const filterVault=()=>{
        vaultFilter=$('#vSearch').value;
        const term=vaultFilter.trim().toLowerCase();
        let visible=0;
        box.querySelectorAll('.vitem').forEach((row,i)=>{
          row.hidden=!(rows[i].site+' '+rows[i].username).toLowerCase().includes(term);
          if(!row.hidden)visible++;
        });
        $('#vImpMsg').textContent=rows.length&&!visible?'No matching credentials.':'';
      };
      $('#vSearch').oninput=filterVault;
      filterVault();
      $('#vAdd').onclick=()=>{clearSecrets();vaultEditing={id:0,site:curHost,username:'',password:''};page(false);(curHost?$('#vUser'):$('#vSite'))?.focus()};
      $('#vImp').onclick=()=>send('vault_import_csv');
      $('#vLock').onclick=()=>{clearSecrets();send('vault_lock')};
      if(vaultEditing){
        $('#vPass').value=vaultEditing.password||'';
        $('#vGen').onclick=()=>{$('#vPass').value=genPassword()};
        $('#vCancel').onclick=()=>{vaultEditing=null;page(false)};
        $('#vSave').onclick=()=>{
          const site=$('#vSite').value.trim(),username=$('#vUser').value.trim(),password=$('#vPass').value;
          const field=$('#vSite');
          try{
            const u=new URL(site.includes('://')?site:'https://'+site);
            if(!/^https?:$/.test(u.protocol)||u.username||u.password||!u.hostname||/[\s@*]/.test(site))throw Error();
          }catch{field.setCustomValidity('Enter a valid website, such as example.com');field.reportValidity();field.oninput=()=>field.setCustomValidity('');return}
          if(!password){$('#vPass').focus();return}
          send('vault_save','',vaultEditing.id,{site,username,password});
          vaultEditing=null;
        };
      }
      box.querySelectorAll('[data-vact]').forEach(btn=>{
        btn.onclick=()=>{
          const id=+btn.dataset.vid,act=btn.dataset.vact,item=vault.items.find(x=>x.id===id);
          if(!item)return;
          if(act==='fill'){send('vault_fill','',id)}
          else if(act==='show'&&vaultShown.has(id)){clearSecrets();page(false)}
          else if(['show','edit','copy'].includes(act)){
            clearSecrets();send('vault_secret',act,id,{seq:secretSeq});
            if(act==='copy')page(false)
          }
          else if(act==='del'){send('vault_delete','',id)}
        };
      });
    }
 }else if(category===5){
    box.innerHTML=
      card('Data and access',
        toggle('encrypt_profile','Encrypt local profile (history, bookmarks, notes, sessions)')+
        toggle('memory_history','In-memory history only')+
        toggle('hello_lock','Lock browser with Windows Hello')+
        info('Profile encryption uses your Windows account (DPAPI). In-memory history clears saved history immediately.'))+
      card('Network and downloads',
        toggle('https_only','HTTPS-Only mode')+
        toggle('adblock','Block ads (AdBlock)')+
        toggle('trackers','Block trackers')+
        info('Tracking prevention')+choices('tracking_level',['Basic','Balanced','Strict'],[0,1,2])+
        toggle('safe_downloads','Block background and risky executable downloads'))+
      card('Site permissions',
        toggle('block_camera','Block camera access')+
        toggle('block_mic','Block microphone access')+
        toggle('block_geo','Block location (geolocation)')+
        toggle('block_notify','Block notifications')+
        info('Changes apply to new requests in all tabs. Reload a site to stop an existing capture.'))+
      card('Clear browsing data',
        '<div class="clr-list">'+
        '<label class="clr-item"><input type="checkbox" id="clrHist" checked> Browsing history &amp; recent searches</label>'+
        '<label class="clr-item"><input type="checkbox" id="clrCook" checked> Cookies &amp; site logins</label>'+
        '<label class="clr-item"><input type="checkbox" id="clrCache" checked> Cached images &amp; files</label>'+
        '</div><div class="choices"><button class="primary" id="clrRun" style="flex:none;padding:0 18px">Clear selected data</button></div><p id="clrMsg"></p>');
    if(indexing)return;
    $('#clrRun').onclick=()=>send('clear_data','',0,{history:$('#clrHist').checked,cookies:$('#clrCook').checked,cache:$('#clrCache').checked});
 }else if(category===6){

    const custom=prefs.hotkeys||{};
    const hasCustom=Object.keys(custom).length>0;
    box.innerHTML=card('',
      `<div class="row" style="margin:-6px 0 8px"><h3>Custom keyboard shortcuts</h3>${hasCustom?'<button class="option" id="hkReset" style="flex:none;height:30px;padding:0 12px">Reset defaults</button>':''}</div>`+
      info('Click any shortcut to rebind it. Press Backspace while recording to reset a single shortcut, or Esc to cancel.')+
      '<div class="hk-grid">'+bindList.map(([cmd,label,def])=>{
        const val=custom[cmd]||def;
        const isC=!!custom[cmd];
        return `<div class="row"><span>${label}</span><button class="hk-btn${isC?' custom':''}" data-hk="${cmd}" data-def="${def}" title="Click to change">${esc(val)}</button></div>`;
      }).join('')+'</div>'
    );
    if(indexing)return;
    if($('#hkReset'))$('#hkReset').onclick=()=>{set('hotkeys',{});page(false)};
    box.querySelectorAll('[data-hk]').forEach(btn=>{
      btn.onclick=()=>{
        if(hkRecording)hkRecording.el.classList.remove('recording');
        btn.classList.add('recording');
        btn.textContent='Press keys…';
        hkRecording={cmd:btn.dataset.hk,def:btn.dataset.def,el:btn};
      };
    });
 }
 else box.innerHTML='';
}
let filterTimer=0,unfiltered=0;
$('#filter').oninput=()=>{
 clearTimeout(filterTimer);
 filterTimer=setTimeout(()=>{if(!$('#filter').value.trim())category=unfiltered;$('article').scrollTop=0;page(false,true)},100)
};
$('#filter').onfocus=()=>{if(!$('#filter').value)unfiltered=category};
$('#filter').onkeydown=e=>{if(e.key==='Enter'){clearTimeout(filterTimer);if(!$('#filter').value.trim())category=unfiltered;page(false,true);$('#sections .chosen')?.click()}};
const items=$('#items');
function drawLibrary(){
 let list=library[panel]||[],term=$('#find')?.value.toLowerCase()||'';
 $('#entries').innerHTML=list.map((l,i)=>[l,i]).filter(([l])=>((l.title||'')+' '+(l.url||'')).toLowerCase().includes(term)).map(([l,i])=>`<div class="entry"><button class="open" data-open="${i}" title="${esc(l.url)}"><span>${esc(l.title||l.url)}</span><small>${esc(hostOf(l.url))}</small></button><button title="Remove" class="remove" data-remove="${i}">&#xe711;</button></div>`).join('');
 if(!list.length)$('#entries').innerHTML=info(panel==='history'?'No browsing history yet.':'Press Ctrl+D or click the star to add a bookmark.');
 if($('#confirm'))$('#confirm').hidden=!list.length&&!library.closed;
}
function edit(i){
 const l=state.shortcuts[i];$('#heading').textContent=l?'Edit shortcut':'New shortcut';
 items.innerHTML=info('Name')+'<input id="linkName" maxlength="30">'+info('Web address')+'<input id="linkUrl" maxlength="8192"><p id="warning"></p>'+opt('saveLink','Save',true)+(l?opt('deleteLink','Remove shortcut'):'');
 $('#linkName').value=l?.title||'';$('#linkUrl').value=l?.url||'';
 const save=remove=>send('shortcut',$('#linkUrl').value,i,{title:$('#linkName').value,remove});
 action('saveLink').onclick=()=>save(false);if(l)action('deleteLink').onclick=()=>save(true);
 $('#linkUrl').onkeydown=e=>{if(e.key==='Enter')save(false)};$('#linkName').focus()
}
let snapClearTimer=null;
function openPanel(p){
 clearTimeout(snapClearTimer);
 panel=p.name;library=p;
 if(p.category!==undefined&&p.category>=0)category=p.category;
 const snap=$('#snapshot');
 if(!isPopup){
   if(p.snap){
     const url='https://vesper.internal/local/snap.jpg?t='+p.snap;
     const done=()=>requestAnimationFrame(()=>requestAnimationFrame(()=>send('panel_ready')));
     if(snap.src===url&&snap.complete&&snap.naturalWidth){snap.hidden=false;done()}
     else{snap.onload=done;snap.onerror=done;snap.src=url;snap.hidden=false}
   }else if(p.image){snap.src='data:image/jpeg;base64,'+p.image;snap.hidden=false;send('panel_ready')}
   else send('panel_ready');
 }
 $('#mask').hidden=false;
 const isDrop=panel==='menu'||panel==='save_cred';
 $('#mask').classList.toggle('side',panel!=='settings'&&!isDrop);
 $('#mask').classList.toggle('drop',isDrop);
 $('#settings').hidden=panel!=='settings';
 $('#drawer').hidden=panel==='settings'||isDrop;
 $('#menu').hidden=panel!=='menu';
 $('#savecred').hidden=panel!=='save_cred';
 if($('#omnibox'))$('#omnibox').hidden=true;
 if($('#dlpop'))$('#dlpop').hidden=true;
 if($('#libpop'))$('#libpop').hidden=true;
 if($('#tabmenu'))$('#tabmenu').hidden=true;
 if(!isPopup)scene();
 if(panel==='save_cred'){
   $('#savecred').innerHTML=
     `<div class="sc-head"><div class="sc-ico">${svgIcon('key')}</div><div><b>${p.update?'Update password?':'Save password?'}</b><small>${esc(p.site||'')}</small></div><button id="scClose" title="Close">&#xe8bb;</button></div>`+
     `<div class="sc-field"><label>Username</label><input id="scUser" value="${esc(p.username||'')}" placeholder="Username or email"></div>`+
     `<div class="sc-field"><label>Password</label><input type="password" placeholder="Hidden" readonly style="opacity:.75;font-family:Consolas,monospace"></div>`+
     `<p class="sc-note">Encrypted locally with Windows DPAPI · Unlocked via Windows Hello.</p>`+
     `<div class="sc-acts"><button id="scSave" class="primary">${p.update?'Update':'Save'}</button><button id="scNo" class="option">Not now</button></div>`;
   $('#scSave').onclick=()=>send('cred_save','',0,{username:$('#scUser').value.trim()});
   $('#scNo').onclick=()=>send('cred_dismiss');
   $('#scClose').onclick=()=>send('cred_dismiss');
   if(isPopup)requestAnimationFrame(()=>send('popup_height','',Math.ceil($('#savecred').scrollHeight)+2));
   return;
 }
 if(panel==='menu'){
    const row=(act,ic,label,key='',cls='')=>`<button class="mitem${cls?' '+cls:''}" data-m="${act}">${svgIcon(ic)}<span>${label}</span>${key?'<em>'+esc(prefs.hotkeys?.[act]||key)+'</em>':''}</button>`;
    const updRow=state.update?row('update','downloads','Update available · v'+esc(state.update),'','upd')+'<div class="msep"></div>':'';
    $('#menu').innerHTML=
      `<div class="mhead">${logo}<b>VESPER</b><small>${$('#verpill').textContent}</small><button data-act="dismiss" title="Close">&#xe8bb;</button></div>`+
      updRow+
      row('add','add','New tab','Ctrl+T')+
      row('incognito','private','New Incognito window','Ctrl+Shift+N')+
      row('reopen','reopen','Reopen closed tab','Ctrl+Shift+T')+
      row('find','search','Find in page','Ctrl+F')+
      row('full','full','Full screen','F11')+
      '<div class="msep"></div>'+
      row('favorites','favorites','Bookmarks','Ctrl+Shift+O')+
      row('bookmarks_bar','favorites','Bookmarks bar','Ctrl+Shift+B')+
      row('tabs_search','search','Search open tabs','Ctrl+Shift+A')+
      row('history','history','History','Ctrl+H')+
      row('downloads','downloads','Downloads','Ctrl+J')+
      row('notes','notes','Notes')+
      '<div class="msep"></div>'+
      row('appearance','palette','Customize')+
      row('passwords','key','Passwords')+
      row('privacy','shield','Privacy & Security')+
      row('settings','settings','Settings','Ctrl+,')+
      row('report_bug','bug','Report a bug')+
      '<div class="msep"></div>'+
      row('quit','quit','Exit VESPER','','danger');
    if(isPopup)requestAnimationFrame(()=>send('popup_height','',Math.ceil($('#menu').scrollHeight)+2));
    return;
 }
 if(panel==='settings'){clearTimeout(filterTimer);$('#filter').value='';unfiltered=category;if(category===4)send('vault_status');page(false);$('#filter').focus();revealSettings();return}
 $('#heading').textContent=({notes:'Notes',links:'Shortcuts',tab:'Tab',engine:'Search engine',history:'History',favorites:'Bookmarks',downloads:'Downloads',tabs_search:'Open tabs'})[panel];
 items.innerHTML=panel==='downloads'?info('Loading downloads…'):'';items.scrollTop=0;
 if(panel==='tabs_search'){
    items.innerHTML='<input id="tabFind" placeholder="Search open tabs…"><div id="tabList"></div>';
    const draw=()=>{
      const q=$('#tabFind').value.trim().toLowerCase();
      const rows=(state.tabs||[]).filter(t=>(t.title+' '+(t.url||'')).toLowerCase().includes(q));
      $('#tabList').innerHTML=rows.length?rows.map(t=>`<div class="entry"><button class="open" data-tswitch="${t.id}"><span>${esc(t.title)}</span><small>${t.id===state.id?'Current tab':t.discarded?'Memory saved':'Open'}</small></button><button title="Close tab" class="remove" data-tclose="${t.id}">&#xe711;</button></div>`).join(''):info('No matching open tabs.');
      $('#tabList').querySelectorAll('[data-tswitch]').forEach(b=>b.onclick=()=>{send('tab','select',+b.dataset.tswitch);send('dismiss')});
      $('#tabList').querySelectorAll('[data-tclose]').forEach(b=>b.onclick=()=>{send('tab','remove',+b.dataset.tclose);setTimeout(draw,60)});
    };
    $('#tabFind').oninput=draw;
    $('#tabFind').onkeydown=e=>{if(e.key==='Enter')$('#tabList [data-tswitch]')?.click()};
    draw();$('#tabFind').focus();
    return;
 }
 if(panel==='notes'){
    items.innerHTML=info('Notes are saved automatically on this PC.')+'<textarea maxlength="100000" aria-label="Notes"></textarea>';
    const box=$('textarea');let notesT=0;box.value=p.notes||'';
    box.oninput=()=>{clearTimeout(notesT);notesT=setTimeout(()=>send('notesChanged',box.value),250)};
    box.onblur=()=>{clearTimeout(notesT);send('notesChanged',box.value)};
    box.focus();box.selectionStart=box.selectionEnd=box.value.length
 }else if(panel==='history'||panel==='favorites'){
    items.innerHTML='<input id="find" placeholder="Search by title or address">'+(panel==='history'?'<button class="option" id="confirm">Clear history</button>':'<button class="option" id="impFav">Import from Chrome / Edge</button><p id="impMsg"></p>')+'<div id="entries"></div>';
    if($('#impFav'))$('#impFav').onclick=()=>send('import_bookmarks');
    $('#find').oninput=drawLibrary;$('#find').focus();drawLibrary();
    if($('#confirm'))$('#confirm').onclick=()=>{items.innerHTML=info('Clear browsing history and recently closed tabs? Bookmarks and site data will stay on this device.')+opt('clear','Clear',true)+opt('cancel','Cancel');action('cancel').onclick=()=>openPanel(library)}
 }else if(panel==='links'){
    items.innerHTML=state.shortcuts.map((l,i)=>`<button class="option" data-edit="${i}">${esc(l.title)}</button>`).join('')+(state.shortcuts.length<6?`<button class="option" data-edit="${state.shortcuts.length}">+ Add shortcut</button>`:'');
    if(editIndex!==null){edit(editIndex);editIndex=null}
 }else if(panel==='engine')items.innerHTML=engines.map((n,i)=>`<button class="${prefs.engine===i?'primary':'option'}" data-pref="engine" data-val="${i}">${engineIcon(i)}${n}</button>`).join('');
 else if(panel==='tab'){
    const t=state.tabs.find(t=>t.id===menuId);
    if(!t)return send('dismiss');
    const cmd=(k,l)=>`<button class="option" data-tab="${k}">${l}</button>`;
    const essList=state.essentials||[];
    const inEss=t.url&&essList.some(e=>e.url===t.url);
    const essBtn=t.url?`<button class="option" id="tabEss">${inEss?'Remove from Essentials':`Add to Essentials (${essList.length}/12)`}</button>`:'';
    items.innerHTML=info(t.title)+essBtn+cmd('pin',t.pinned?'Unpin tab':'Pin tab')+cmd('duplicate','Duplicate tab')+(t.loaded?cmd('mute',t.mute?'Unmute tab':'Mute tab'):'')+(state.tabs.length>1?cmd('others','Close other tabs'):'')+cmd('remove','Close tab');
    if($('#tabEss'))$('#tabEss').onclick=()=>send('essential',t.url,0,{title:t.title,remove:inEss});
 }
}
function dismiss(){
 stopSettingsMotion();clearSecrets();hkRecording=null;
 panel='';library={};$('#mask').hidden=true;$('#mask').classList.remove('side','drop');$('#menu').hidden=true;$('#menu').innerHTML='';$('#savecred').hidden=true;$('#savecred').innerHTML='';items.innerHTML='';$('#options').innerHTML='';scene();
 clearTimeout(snapClearTimer);
 snapClearTimer=setTimeout(()=>{if(!panel){$('#snapshot').hidden=true;$('#snapshot').removeAttribute('src')}},180);
}
let editIndex=null;
document.addEventListener('click',e=>{
 if(e.target===$('#mask'))return send('dismiss');
 const tab=e.target.closest('.tab');
 if(tab){
   const muteBtn=e.target.closest('[data-mute]');
   if(muteBtn)return send('tab','mute',+muteBtn.dataset.mute);
   return send('tab',e.target.closest('button')?'remove':'select',+tab.dataset.id);
 }
 const b=e.target.closest('button');if(!b)return;
 const d=b.dataset;
 if(d.pref){
    let v=d.val===undefined?!prefs[d.pref]:d.pref==='accent'||d.pref==='saver'?d.val:d.val==='true'?true:d.val==='false'?false:+d.val;
    if(d.pref==='wallpaper'&&v===4&&!prefs.custom)return send('pick');
    set(d.pref,v);if(panel==='engine')send('dismiss')
 }else if(d.page!==undefined){category=+d.page;if(category===4)send('vault_status');page()}
 else if(d.link!==undefined){const l=state.shortcuts[+d.link];if(l)send('go',l.url);else send('links')}
 else if(d.edit!==undefined)edit(+d.edit);
 else if(d.tab)send('tab',d.tab,menuId);
 else if(d.site!==undefined)send('exception',d.site,0,{remove:true});
 else if(d.open!==undefined)send('go',library[panel][+d.open].url);
 else if(d.remove!==undefined)send('remove',library[panel][+d.remove].url);
 else if(d.m){
    if(isPopup&&['appearance','passwords','privacy','settings'].includes(d.m)){$('#menu').hidden=true}
    if(d.m==='appearance'){category=0;send('settings','',0)}
    else if(d.m==='passwords'){category=4;send('settings','',4)}
    else if(d.m==='privacy'){category=5;send('settings','',5)}
    else if(d.m==='update'){send('update_install')}
    else if(d.m==='report_bug'){send('dismiss');send('new','https://e3x4i.cc/crash-logs')}
    else if(d.m==='settings'){send('settings','',-1)}
    else if(d.m==='add'||d.m==='incognito'||d.m==='reopen'||d.m==='find'||d.m==='full'||d.m==='bookmarks_bar'){send('dismiss');send(d.m)}
    else send(d.m);
 }
 else if(d.act==='shield'){category=5;send('settings','',5)}
 else if(d.act&&['downloads','favorites','history'].includes(d.act)){
   if(d.act==='downloads')b.classList.remove('dl-unread');
   const r=b.getBoundingClientRect();
   send(d.act,'',0,{ax:r.left,ay:r.top,aw:r.width,ah:r.height});
 }
 else if(d.act&&!['saveLink','deleteLink','cancel'].includes(d.act))send(d.act);
});
document.onauxclick=e=>{
 if(e.button!==1)return;const tab=e.target.closest('.tab'),entry=e.target.closest('[data-open]'),shortcut=e.target.closest('[data-link]');
 if(tab)send('tab','remove',+tab.dataset.id);
 if(entry)send('new',library[panel][+entry.dataset.open].url);
 if(shortcut&&state.shortcuts[+shortcut.dataset.link])send('new',state.shortcuts[+shortcut.dataset.link].url)
};
document.oncontextmenu=e=>{
 const tab=e.target.closest('.tab'),link=e.target.closest('[data-link]');
 if(tab){menuId=+tab.dataset.id;send('tab','menu',menuId,{x:e.clientX,y:e.clientY})}
 if(link){editIndex=+link.dataset.link<6?+link.dataset.link:null;send('links')}
 e.preventDefault()
};
$('#drag').onmousedown=e=>{if(e.button===0)send(e.detail===2?'max':'drag')};
if($('#zdragL'))$('#zdragL').onmousedown=e=>{if(e.button===0)send(e.detail===2?'max':'drag')};
strip.onwheel=e=>{strip.scrollLeft+=e.deltaY};
strip.onmousedown=e=>{if(e.button===1&&e.target.closest('.tab'))e.preventDefault()};
$('#submit').onclick=()=>{closeSuggest();send('go',query.value)};
let omniVisible=false;
function hideOmni(){if(omniVisible){omniVisible=false;send('omni_hide')}}
let acField=null,acItems=[],acIdx=-1,acGhost='',silentFocus=false;
const hostOf=u=>{try{return new URL(u).hostname.replace(/^www\./,'')}catch{return ''}};
function highlightText(text,q){
 if(!q)return esc(text);
 const lo=text.toLowerCase(),qi=lo.indexOf(q.toLowerCase());
 if(qi<0)return esc(text);
 return esc(text.slice(0,qi))+'<b>'+esc(text.slice(qi,qi+q.length))+'</b>'+esc(text.slice(qi+q.length));
}
function renderSuggestHtml(list,sel,q){
 return list.map((it,i)=>{
   const ico=svgIcon('history');
   const sub=it.sub?`<em>${esc(it.sub)}</em>`:'';
   const tag=(i===0&&q&&sel<0&&it.fill.toLowerCase().startsWith(q.toLowerCase())&&it.fill.length>q.length)?'<span class="stag">Tab</span>':'';
   const del=it.kind==='search'?`<button class="sdel" data-sdel="${esc(it.fill)}" title="Remove">&#xe711;</button>`:'';
   return `<div class="sitem${i===sel?' sel':''}" data-sidx="${i}" data-sgo="${esc(it.go)}"><span class="sico">${ico}</span><span class="stxt">${highlightText(it.label,q)}${sub}</span>${tag}${del}</div>`;
 }).join('');
}
function buildSuggest(raw){
 const q=raw.trim().toLowerCase(),out=[],seen=new Set();
 const push=(it)=>{const k=(it.kind==='search'?'s:'+it.fill:'u:'+it.fill).toLowerCase();if(!seen.has(k)){seen.add(k);out.push(it)}};
 const searches=state.searches||[],sites=state.suggest_sites||[],shorts=state.shortcuts||[];
 if(!q){
   for(const s of searches.slice(0,5))push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:100});
   for(const l of sites){if(out.length>=7)break;const h=hostOf(l.u);push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:80})}
   return out.slice(0,7);
 }
 const cands=[];
 for(const s of searches){
   const lo=s.toLowerCase();
   if(lo.startsWith(q))cands.push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:112});
   else if(lo.includes(q))cands.push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:62});
 }
 for(const l of sites){
   const h=hostOf(l.u),hl=h.toLowerCase(),tl=(l.t||'').toLowerCase();
   if(hl.startsWith(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:l.f?122:118});
   else if(tl.startsWith(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:96});
   else if(hl.includes(q)||tl.includes(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:56});
 }
 for(const l of shorts){
   const h=hostOf(l.url),hl=h.toLowerCase(),tl=(l.title||'').toLowerCase();
   if(hl.startsWith(q))cands.push({kind:'site',fill:h,go:l.url,label:h,sub:l.title||'',sc:92});
   else if(tl.startsWith(q))cands.push({kind:'site',fill:h,go:l.url,label:h,sub:l.title||'',sc:84});
 }
 cands.sort((a,b)=>b.sc-a.sc);
 for(const c of cands){if(out.length>=7)break;push(c)}
 return out;
}
function setGhost(field,raw,full){
 const el=field===addr?$('#addrGhost'):$('#queryGhost');
 if(!el)return;
 if(raw&&full&&full.toLowerCase().startsWith(raw.toLowerCase())&&full.length>raw.length){
   acGhost=full;
   el.innerHTML=`<span class="g-typed">${esc(raw)}</span><span class="g-rest">${esc(full.slice(raw.length))}</span>`;
 }else{
   acGhost='';
   el.innerHTML='';
 }
}
function syncSuggestUI(field){
 const raw=field.value;
 if(field===query){
   const box=$('#homeSuggest');
   if(!acItems.length){box.hidden=true;box.innerHTML='';return}
   box.innerHTML=renderSuggestHtml(acItems,acIdx,acIdx<0?raw.trim():'');
   box.hidden=false;
   box.querySelectorAll('.sitem').forEach(el=>{
     el.onmousedown=e=>{
       e.preventDefault();
       if(e.target.closest('.sdel'))return;
       const go=el.dataset.sgo;closeSuggest();send('go',go);
     };
   });
   box.querySelectorAll('.sdel').forEach(b=>{
     b.onmousedown=e=>{e.preventDefault();e.stopPropagation();send('omni_del_search',b.dataset.sdel);setTimeout(()=>updateSuggest(field),40)};
   });
 }else if(field===addr){
   if(!acItems.length){hideOmni();return}
   const r=$('#pill').getBoundingClientRect();
   const h=acItems.length*40+14;
   const w=prefs.sidebar?Math.max(r.width,380):r.width;
   omniVisible=true;send('omni_show','',0,{x:r.left,y:r.bottom+6,w,h,items:acItems,active:acIdx,query:acIdx<0?raw.trim():''});
 }
}
function updateSuggest(field,emptyMode=false){
 if(acField&&acField!==field)closeSuggest();
 acField=field;
 acIdx=-1;
 const raw=emptyMode?'':field.value;
 acItems=buildSuggest(raw);
 const firstMatch=raw?acItems.find(it=>it.fill.toLowerCase().startsWith(raw.toLowerCase())&&it.fill.length>raw.length):null;
 setGhost(field,raw,firstMatch?firstMatch.fill:'');
 syncSuggestUI(field);
}
function closeSuggest(){
 acField=null;acItems=[];acIdx=-1;acGhost='';
 if($('#addrGhost'))$('#addrGhost').innerHTML='';
 if($('#queryGhost'))$('#queryGhost').innerHTML='';
 if($('#homeSuggest')){$('#homeSuggest').hidden=true;$('#homeSuggest').innerHTML=''}
 if(!isPopup)hideOmni();
}
for(const field of [addr,query]){
 field.onfocus=()=>{field.select();if(!silentFocus)updateSuggest(field,field===addr&&!!state.url&&field.value===state.url)};
 field.onmousedown=()=>{if(document.activeElement===field&&!acItems.length)updateSuggest(field,field===addr&&!!state.url&&field.value===state.url)};
 field.oninput=()=>{if(field===query)drafts.set(state.id,query.value);updateSuggest(field)};
 field.onblur=()=>{
   setTimeout(()=>{
     if(document.activeElement!==field){
       if(acField===field)closeSuggest();
       if(field===addr){addr.value=state.url||'';addr.scrollLeft=0}
     }
   },120);
 };
 field.onkeydown=e=>{
   if(e.isComposing)return;

   if(e.key==='Tab'&&acGhost&&acGhost.length>field.value.length){
     e.preventDefault();
     field.value=acGhost;
     if(field===query)drafts.set(state.id,field.value);
     updateSuggest(field);
     return;
   }
   if(e.key==='ArrowRight'&&acGhost&&field.selectionStart===field.value.length&&field.selectionEnd===field.value.length){
     e.preventDefault();
     field.value=acGhost;
     if(field===query)drafts.set(state.id,field.value);
     updateSuggest(field);
     return;
   }
   if(e.key==='ArrowDown'&&acItems.length){
     e.preventDefault();
     acIdx=(acIdx+1)%acItems.length;
     field.value=acItems[acIdx].fill;
     setGhost(field,'','');
     syncSuggestUI(field);
     return;
   }
   if(e.key==='ArrowUp'&&acItems.length){
     e.preventDefault();
     acIdx=acIdx<=0?acItems.length-1:acIdx-1;
     field.value=acItems[acIdx].fill;
     setGhost(field,'','');
     syncSuggestUI(field);
     return;
   }
   if(e.key==='Escape'&&(acItems.length||acGhost)){
     e.preventDefault();e.stopPropagation();
     closeSuggest();
     return;
   }
   if(e.key==='Enter'){
     e.preventDefault();
     const target=(acIdx>=0&&acItems[acIdx])?acItems[acIdx].go:field.value;
     if(target&&target.trim()){closeSuggest();send('go',target)}
   }
 };
}
let hkRecording=null;
function formatKeyEvent(e){
 const modKeys=['Control','Shift','Alt','Meta'];
 if(modKeys.includes(e.key))return null;
 let k=/^Key[A-Z]$/.test(e.code)?e.code.slice(-1).toUpperCase():/^Digit[0-9]$/.test(e.code)?e.code.slice(-1):/^F([1-9]|1[0-2])$/.test(e.code)?e.code:({Comma:',',Period:'.',Slash:'/',Semicolon:';',BracketLeft:'[',BracketRight:']',Minus:'-',Equal:'=',Tab:'Tab',Space:'Space',Home:'Home',ArrowLeft:'Left',ArrowRight:'Right',ArrowUp:'Up',ArrowDown:'Down',PageUp:'PageUp',PageDown:'PageDown'})[e.code];
 if(!k)return null;
 const parts=[];
 if(e.ctrlKey)parts.push('Ctrl');
 if(e.shiftKey)parts.push('Shift');
 if(e.altKey)parts.push('Alt');
 if(!parts.length&&!/^F([1-9]|1[0-2])$/.test(k))return null;
 parts.push(k);
 return parts.join('+');
}
document.onkeydown=e=>{
 if(e.isComposing)return;
 if(isPopup&&panel==='login'){
   const rows=Array.from($('#loginPicker').children);
   if(e.key==='Escape'){e.preventDefault();send('dismiss')}
   else if(e.key==='ArrowDown'||e.key==='ArrowUp'){
     e.preventDefault();
     rows[(rows.indexOf(document.activeElement)+(e.key==='ArrowDown'?1:-1)+rows.length)%rows.length]?.focus();
   }
   return;
 }
 if(hkRecording){
   e.preventDefault();e.stopPropagation();
   const {cmd,def,el}=hkRecording;
   if(e.key==='Escape'){
     el.classList.remove('recording');el.textContent=(prefs.hotkeys||{})[cmd]||def;hkRecording=null;return;
   }
   if(e.key==='Backspace'){
     const next={...(prefs.hotkeys||{})};delete next[cmd];
     hkRecording=null;set('hotkeys',next);page(false);return;
   }
   const combo=formatKeyEvent(e);
   if(combo){
     const next={...(prefs.hotkeys||{})};
     if(combo.toLowerCase()===def.toLowerCase())delete next[cmd];
     else next[cmd]=combo;
     hkRecording=null;set('hotkeys',next);page(false);
   }
   return;
 }
 const custom=prefs.hotkeys||{};
 const combo=formatKeyEvent(e);
 if(combo){
   for(const [c,v] of Object.entries(custom)){
     if(v.toLowerCase()===combo.toLowerCase()){e.preventDefault();send(c);return}
   }
 }
 let k=/^Key[A-Z]$/.test(e.code)?e.code.slice(-1).toLowerCase():/^(F[0-9]+|Tab|PageUp|PageDown|Home|ArrowLeft|ArrowRight|Escape)$/.test(e.code)?e.code.toLowerCase():/^Digit[0-9]$/.test(e.code)?e.code.slice(-1):({Comma:',',Minus:'-',Equal:e.shiftKey?'+':'='})[e.code]||e.key.toLowerCase(),cmd;
 if(e.ctrlKey&&!e.altKey){
    if(e.shiftKey)cmd=({t:'reopen',n:'incognito',o:'favorites',a:'tabs_search',b:'bookmarks_bar',r:'hard',tab:'prev','+':'in'})[k];
    else cmd=({t:'add',f:'find',w:'close',f4:'close',l:'address',e:'address',k:'address',r:'reload',d:'bookmark',j:'downloads',h:'history',',':'settings',tab:'next',pageup:'prev',pagedown:'next','=':'in','+':'in','-':'out','0':'reset',f5:'hard'})[k]||(/^[1-9]$/.test(k)?k:'')
 }else if(e.ctrlKey&&e.altKey){
    if(k==='s')cmd='sidebar_compact';
 }else if(e.altKey)cmd=({d:'address',arrowleft:'back',arrowright:'forward',home:'home',f4:'exit'})[k];
 else cmd=({f11:'full',escape:'escape',f5:'reload',f6:'address'})[k];
 if(cmd&&!custom[cmd]){e.preventDefault();if(cmd==='escape'&&e.target===addr)addr.blur();send(cmd)}
};
api.addEventListener('message',({data:s})=>{
 if(s.kind==='settings_blur'){body.classList.toggle('settings-blur',s.on);return}
 if(s.kind==='popup_theme'){
   prefs.hotkeys=s.hotkeys||{};body.dataset.theme=s.theme??0;
   body.dataset.icons=s.icon_pack??1;
   body.classList.toggle('off',!s.transitions||prefs.motion===false);
   const [ac,ink]=inkFor(s.accent);
   document.documentElement.style.setProperty('--accent',ac);
   document.documentElement.style.setProperty('--ink',ink);
   state.update=s.update||'';
   return;
 }
 if(isPopup){
   const list=$('#loginPicker');
   if(s.kind==='login_picker'){
     panel='login';
     const mask=$('#mask');
     for(const child of mask.children)child.hidden=child!==list;
     mask.hidden=false;
     list.replaceChildren();
     s.names.forEach((name,index)=>{
       const row=document.createElement('button');
       row.textContent=name.trim()||('Account '+(index+1));
       row.title=row.textContent;
       row.dir='auto';
       row.onclick=()=>send('login_pick',s.nonce,index);
       list.append(row);
     });
     list.scrollTop=0;
     list.firstElementChild?.focus({preventScroll:true});
     return;
   }
   if(!list.hidden&&['popup_clear','panel','settings_popup','tab_menu','dl_popup','lib_popup','omni_render'].includes(s.kind)){
     list.hidden=true;list.replaceChildren();panel='';
   }
 }
 if(s.kind==='popup_clear'&&isPopup){
   clearTimeout(filterTimer);
   stopSettingsMotion();clearSecrets();hkRecording=null;panel='';
   $('#mask').hidden=true;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;$('#omnibox').hidden=true;$('#dlpop').hidden=true;$('#libpop').hidden=true;$('#tabmenu').hidden=true;
   return;
 }
 if(s.kind==='settings_popup'&&isPopup){
   prefs=s.prefs||prefs;
   state.url=s.url||'';
   theme();
   panel='settings';
   if(typeof s.category==='number'&&s.category>=0)category=s.category;
   else if(category<0)category=unfiltered>=0?unfiltered:0;
   $('#mask').hidden=false;
   $('#mask').classList.remove('side','drop');
   $('#settings').hidden=false;
   $('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;$('#omnibox').hidden=true;$('#dlpop').hidden=true;$('#libpop').hidden=true;$('#tabmenu').hidden=true;
   clearTimeout(filterTimer);$('#filter').value='';unfiltered=category;
   if(category===4)send('vault_status');
   page(false);
   $('article').scrollTop=0;
   $('#filter').focus({preventScroll:true});
   revealSettings();
   return;
 }
 if(s.kind==='popup_prefs'&&isPopup){
   const oldHello=prefs.hello_lock;
   const oldCustom=prefs.custom;
   prefs=s.prefs||prefs;
   state.url=s.url||'';
   theme();
   if(panel==='settings'&&((category===0&&oldCustom!==prefs.custom)||(category===5&&oldHello!==prefs.hello_lock)))page(false);
   return;
 }
 if(s.kind==='tab_menu'&&isPopup){
   $('#mask').hidden=false;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;$('#omnibox').hidden=true;$('#dlpop').hidden=true;$('#libpop').hidden=true;
   const tm=$('#tabmenu');tm.hidden=false;
   const row=(act,ic,label,cls='')=>`<button class="mitem${cls?' '+cls:''}" data-tm="${act}">${svgIcon(ic)}<span>${label}</span></button>`;
   const essRow=s.url?row('ess',s.in_ess?'bookmark':'spark',s.in_ess?'Remove from Essentials':`Add to Essentials (${s.ess_count}/12)`):'';
   tm.innerHTML=
     essRow+
     row('pin','favorites',s.pinned?'Unpin tab':'Pin tab')+
     row('duplicate','tabs','Duplicate tab')+
     (s.loaded?row('mute','shield',s.mute?'Unmute tab':'Mute tab'):'')+
     '<div class="msep"></div>'+
     (s.tab_count>1?row('others','reopen','Close other tabs'):'')+
     row('remove','quit','Close tab','danger');
   tm.querySelectorAll('[data-tm]').forEach(b=>b.onclick=()=>{
     const a=b.dataset.tm;
     if(a==='ess')send('essential',s.url,0,{title:s.title,remove:!!s.in_ess});
     else send('tab',a,s.id);
   });
   requestAnimationFrame(()=>send('popup_height','',Math.max(120,Math.ceil(tm.scrollHeight)+4)));
   return;
 }
 if(s.kind==='dl_popup'&&isPopup){
   $('#mask').hidden=false;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;$('#omnibox').hidden=true;$('#tabmenu').hidden=true;$('#libpop').hidden=true;
   const dp=$('#dlpop');dp.hidden=false;
   if(s.animate){
     dp.classList.remove('pop-from-bottom','pop-from-top');
     void dp.offsetWidth;
     dp.classList.add(s.origin==='bottom'?'pop-from-bottom':'pop-from-top');
   }
   const list=s.items||[];
   const sig=list.map(d=>`${d.id}:${d.status}:${d.name}`).join('|');
   if(!s.animate&&dp.dataset.sig===sig&&list.length){
     list.forEach((d,i)=>{
       const row=dp.querySelector(`[data-dlrow="${i}"]`);
       if(!row)return;
       const sm=row.querySelector('.dl-meta small');
       const bar=row.querySelector('.dl-bar div');
       if(sm)sm.textContent=d.status==='Paused'?`Paused · ${Math.max(0,d.pct||0)}%`:d.status==='Downloading'?(d.pct>=0?`Downloading · ${d.pct}%`:'Downloading…'):d.status;
       if(bar)bar.style.width=Math.max(6,d.pct||0)+'%';
     });
     return;
   }
   dp.dataset.sig=sig;
   const bodyHtml=list.length?list.map((d,i)=>{
     const active=d.status==='Downloading'||d.status==='Paused';
     const paused=d.status==='Paused';
     const done=d.status==='Completed'&&d.path;
     const canceled=d.status==='Canceled'||d.status==='Interrupted';
     const bar=active?`<div class="dl-bar${paused?' paused':''}"><div style="width:${Math.max(6,d.pct||0)}%"></div></div>`:'';
     const sub=active?(paused?`Paused · ${Math.max(0,d.pct||0)}%`:d.pct>=0?`Downloading · ${d.pct}%`:'Downloading…'):d.status;
     const acts=active
       ?`<div class="dl-btns"><button data-dl${paused?'resume':'pause'}="${d.id||0}" title="${paused?'Resume':'Pause'}">${paused?'&#xe768;':'&#xe769;'}</button><button class="danger" data-dlcancel="${d.id||0}" title="Cancel download">&#xe711;</button></div>`
       :done
         ?`<div class="dl-btns"><button data-dlfold="${esc(d.path)}" title="Show in folder">&#xe8b7;</button><button data-dlopen="${esc(d.path)}" title="Open file">&#xe8a7;</button><button class="danger" data-dldel="${d.id||0}" data-dlpath="${esc(d.path)}" title="Delete file">&#xe74d;</button></div>`
         :`<div class="dl-btns"><button class="danger" data-dldel="${d.id||0}" data-dlpath="${esc(d.path||'')}" title="Remove">&#xe74d;</button></div>`;
     const icoCls=done?' done':canceled?' canceled':'';
     const icoChr=done?'&#xe73e;':canceled?'&#xe711;':paused?'&#xe769;':'&#xe896;';
     return `<div class="dl-row" data-dlrow="${i}"><div class="dl-ico${icoCls}">${icoChr}</div><div class="dl-meta"${done?` data-dlopen="${esc(d.path)}" title="Click to open"`:''}><b>${esc(d.name)}</b><small>${esc(sub)}</small>${bar}</div>${acts}</div>`;
   }).join(''):info('No downloads in this session yet.');
   const clrBtn=list.some(d=>d.status!=='Downloading'&&d.status!=='Paused')?'<button class="dlp-clr" id="dlClr">Clear</button>':'';
   dp.innerHTML=`<div class="dlp-head"><b>Downloads</b>${clrBtn}<button data-act="dismiss" title="Close">&#xe8bb;</button></div>`+bodyHtml;
   if($('#dlClr'))$('#dlClr').onclick=()=>send('dl_clear');
   dp.querySelectorAll('[data-dlpause]').forEach(b=>b.onclick=()=>send('dl_pause','',+b.dataset.dlpause));
   dp.querySelectorAll('[data-dlresume]').forEach(b=>b.onclick=()=>send('dl_resume','',+b.dataset.dlresume));
   dp.querySelectorAll('[data-dlcancel]').forEach(b=>b.onclick=()=>send('dl_cancel','',+b.dataset.dlcancel));
   dp.querySelectorAll('[data-dldel]').forEach(b=>b.onclick=()=>send('dl_delete',b.dataset.dlpath||'',+b.dataset.dldel));
   dp.querySelectorAll('[data-dlopen]').forEach(b=>b.onclick=()=>{send('dl_open',b.dataset.dlopen);send('dismiss')});
   dp.querySelectorAll('[data-dlfold]').forEach(b=>b.onclick=()=>{send('dl_folder',b.dataset.dlfold);send('dismiss')});
   requestAnimationFrame(()=>send('popup_height','',Math.min(440,Math.max(130,Math.ceil(dp.scrollHeight)+8))));
   return;
 }
 if(s.kind==='lib_popup'&&isPopup){
   $('#mask').hidden=false;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;$('#omnibox').hidden=true;$('#tabmenu').hidden=true;$('#dlpop').hidden=true;
   const lp=$('#libpop');lp.hidden=false;
   if(s.animate){
     lp.classList.remove('pop-from-bottom','pop-from-top');
     void lp.offsetWidth;
     lp.classList.add(s.origin==='bottom'?'pop-from-bottom':'pop-from-top');
   }
   const isFav=s.name==='favorites';
   const all=s.items||[];
   const prevQ=$('#lpFind')?$('#lpFind').value:'';
   lp.innerHTML=
     `<div class="dlp-head"><b>${isFav?'Bookmarks':'History'}</b><button data-act="dismiss" title="Close">&#xe8bb;</button></div>`+
     `<input id="lpFind" placeholder="Search ${isFav?'bookmarks':'history'}…" value="${esc(prevQ)}">`+
     (isFav?'<button class="lp-act" id="lpImp">Import from Chrome / Edge</button><small id="impMsg" style="margin:0"></small>':'<button class="lp-act" id="lpClr">Clear history</button>')+
     `<div class="lp-list" id="lpList"></div>`;
   const drawLp=()=>{
     const q=($('#lpFind')?.value||'').trim().toLowerCase();
     const rows=all.filter(x=>!q||((x.title||'')+' '+(x.url||'')).toLowerCase().includes(q)).slice(0,80);
     const listEl=$('#lpList');
     listEl.innerHTML=rows.length?rows.map((x,i)=>{
       const h=hostOf(x.url);
       return `<div class="lp-row"><button class="lp-open" data-lpo="${esc(x.url)}">${brand(h)}<div class="lp-txt"><span>${esc(x.title||h)}</span><small>${esc(h)}</small></div></button><button class="remove" data-lpr="${esc(x.url)}" title="Remove">&#xe711;</button></div>`;
     }).join(''):info(q?'No matches.':isFav?'No bookmarks yet. Press Ctrl+D to save a page.':'No browsing history yet.');
     bindFavFallback(listEl,'');
     listEl.querySelectorAll('[data-lpo]').forEach(b=>{
       b.onclick=()=>{send('go',b.dataset.lpo);send('dismiss')};
       b.onmousedown=e=>{if(e.button===1){e.preventDefault();send('new',b.dataset.lpo);send('dismiss')}};
     });
     listEl.querySelectorAll('[data-lpr]').forEach(b=>b.onclick=()=>send('remove_lib',b.dataset.lpr,0,{kind:s.name}));
   };
   $('#lpFind').oninput=drawLp;
   if($('#lpImp'))$('#lpImp').onclick=()=>send('import_bookmarks');
   if($('#lpClr'))$('#lpClr').onclick=()=>send('clear');
   drawLp();
   requestAnimationFrame(()=>send('popup_height','',Math.min(480,Math.max(180,Math.ceil(lp.scrollHeight)+8))));
   return;
 }
 if(s.kind==='vault_imported'&&$('#vImpMsg')){$('#vImpMsg').textContent=s.count?`Imported ${s.count} passwords from CSV into encrypted vault.`:'No new passwords imported.'}
 if(s.kind==='omni_render'&&isPopup){
   $('#mask').hidden=false;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;
   if($('#dlpop'))$('#dlpop').hidden=true;
   if($('#libpop'))$('#libpop').hidden=true;
   if($('#tabmenu'))$('#tabmenu').hidden=true;
   const box=$('#omnibox');box.hidden=false;
   box.innerHTML=renderSuggestHtml(s.items||[],s.active??-1,s.query||'');
   box.querySelectorAll('.sitem').forEach(el=>{
     el.onmousedown=e=>{
       e.preventDefault();
       if(e.target.closest('.sdel'))return;
       send('omni_pick',el.dataset.sgo);
     };
   });
   box.querySelectorAll('.sdel').forEach(b=>{
     b.onmousedown=e=>{e.preventDefault();e.stopPropagation();send('omni_del_search',b.dataset.sdel)};
   });
   return;
 }
 if(s.kind==='state'){
    if(!ready){
       ready=true;render(s);
       const sp=$('#splash');
       if(sp){
          if(!prefs.motion||!prefs.transitions)sp.remove();
          else setTimeout(()=>{sp.classList.add('done');setTimeout(()=>sp.remove(),450)},620);
       }
    }else render(s);
 }
 if(s.kind==='focus'){const f=$('#'+s.field);if(f){silentFocus=true;f.focus();f.select();silentFocus=false}}
 if(s.kind==='icon'){if(s.icon)icons.set(s.id,s.icon);else icons.delete(s.id);drawTabs()}
 if(s.kind==='panel')openPanel(s);
 if(s.kind==='dismiss')dismiss();
 if(s.kind==='custom'){customStamp=Date.now();if(panel==='settings')page(false)}
 if(s.kind==='invalid'&&$('#warning'))$('#warning').textContent='Check the web address';
 if(s.kind==='badSite'&&$('#siteInput')){$('#warning').textContent='Enter a site such as example.com (up to 100 sites)';$('#siteInput').select()}
 if(s.kind==='exceptions'&&panel==='settings'&&category===3){page(false);$('#siteInput')?.focus()}
 if(s.kind==='library'){Object.assign(library,s);if($('#entries'))drawLibrary();else openPanel(library)}
 if(s.kind==='vault_copy'){
   if(s.seq!==secretSeq||category!==4||panel!=='settings')return;
   const btn=$('[data-vact="copy"][data-vid="'+s.id+'"]');
   if(btn){btn.textContent=s.ok?'Copied':'Copy failed';setTimeout(()=>btn.textContent='Copy',1500)}
   return
 }
 if(s.kind==='vault_secret'){
   if(s.seq!==secretSeq||panel!=='settings'||category!==4||!vault.unlocked)return;
   const item=vault.items.find(x=>x.id===s.id);if(!item)return;
   if(s.action==='edit')vaultEditing={...item,password:s.value};
   else vaultShown.set(s.id,s.value);
   page(false);
   if(s.action==='show')hideTimer=setTimeout(()=>{clearSecrets();if(panel==='settings'&&category===4)page(false)},30000);
   return
 }
 if(s.kind==='vault'){clearSecrets();vault={unlocked:!!s.unlocked,denied:!!s.denied,count:s.count||0,items:s.items||[]};if(!vault.unlocked){vaultEditing=null;vaultShown.clear()}if(panel==='settings'&&category===4)page(false)}
 if(s.kind==='downloads'&&panel==='downloads'){
   items.innerHTML=s.items.length?s.items.map(d=>{
     const done=d.status==='Completed'&&d.path;
     const bar=d.status==='Downloading'?`<div class="dl-bar"><div style="width:${Math.max(4,d.pct||0)}%"></div></div>`:'';
     const acts=done?`<div class="dl-acts"><button data-dlopen="${esc(d.path)}">Open</button><button data-dlfold="${esc(d.path)}">Show in folder</button></div>`:'';
     return `<div class="dl-card"><b>${esc(d.name)}</b><small>${esc(d.status)}${d.status==='Downloading'&&d.pct>=0?' · '+d.pct+'%':''}</small>${bar}${acts}</div>`;
   }).join(''):info('No downloads in this session yet.');
   items.querySelectorAll('[data-dlopen]').forEach(b=>b.onclick=()=>send('dl_open',b.dataset.dlopen));
   items.querySelectorAll('[data-dlfold]').forEach(b=>b.onclick=()=>send('dl_folder',b.dataset.dlfold));
 }
 if(s.kind==='find_open'){$('#findInput').focus();$('#findInput').select()}
 if(s.kind==='find_res'){$('#findCount').textContent=`${s.active||0} / ${s.count||0}`}
 if(s.kind==='imported'&&$('#impMsg')){$('#impMsg').textContent=s.count?`Imported ${s.count} bookmarks from Chrome / Edge.`:'No new bookmarks found in Chrome / Edge.'}
 if(s.kind==='data_cleared'&&$('#clrMsg')){$('#clrMsg').textContent='Selected browsing data cleared.'}
});
const findIn=$('#findInput');
findIn.oninput=()=>send('find',findIn.value,0,{next:false,back:false});
findIn.onkeydown=e=>{
 if(e.key==='Enter'){e.preventDefault();send('find',findIn.value,0,{next:true,back:e.shiftKey})}
 else if(e.key==='Escape'){e.preventDefault();send('find_close')}
};
$('#findPrev').onclick=()=>send('find',findIn.value,0,{next:true,back:true});
$('#findNext').onclick=()=>send('find',findIn.value,0,{next:true,back:false});
$('#findClose').onclick=()=>send('find_close');
send('ready');



package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   
   public class RayCast
   {
      
      public static var found:Boolean;
      
      public static var tx:Number;
      
      public static var ty:Number;
      
      public static var px:Number;
      
      public static var py:Number;
      
      public static var DX:Number;
      
      public static var DY:Number;
      
      public static var dist:Number;
      
      public static var next_y:Number;
      
      public static var corn:Array;
      
      public static var next_x:Number;
      
      public static var report:RayCastReport;
      
      public static var vx:Number;
      
      public static var vy:Number;
      
      public static var dir_x:int;
      
      public static var dir_y:int;
      
      public static var dot:Number;
      
      public static var line_rect:Rect;
      
      public static var map_x:int;
      
      public static var map_y:int;
      
      public static var g:Game;
      
      public static var i:int;
      
      public static var j:int;
      
      public static var num_corners_inside:int;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public function RayCast()
      {
         super();
      }
      
      public static function init(param1:Game) : void
      {
         g = param1;
         corn = new Array(4);
         i = 0;
         while(i < 4)
         {
            corn[i] = new Dot();
            var _loc3_:int = 1;
            i = _loc3_;
         }
         line_rect = new Rect();
      }
      
      public static function cast(param1:Line, param2:Array) : RayCastReport
      {
         map_x = param1.a.x * g.SCALE >> 0;
         map_y = param1.a.y * g.SCALE >> 0;
         if(isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
         {
            return new RayCastReport(param2[map_y][map_x].b,map_x,map_y,param1.a.x,param1.a.y,param2[map_y][map_x].b.sideOf(param1.a.x,param1.a.y));
         }
         if(param1.dx != 0)
         {
            DX = 1 / param1.dx;
         }
         else
         {
            DX = 0;
         }
         if(param1.dy != 0)
         {
            DY = 1 / param1.dy;
         }
         else
         {
            DY = 0;
         }
         dir_x = param1.dx < 0 ? -1 : 1;
         dir_y = param1.dy < 0 ? -1 : 1;
         px = param1.a.x - map_x * g.scale;
         py = param1.a.y - map_y * g.scale;
         tx = param1.dx < 0 ? 0 : g.scale;
         ty = param1.dy < 0 ? 0 : g.scale;
         dist = 0;
         i = 0;
         while(i < 100)
         {
            next_x = Math.abs((px - tx) * DX);
            next_y = Math.abs((py - ty) * DY);
            if(next_x < next_y || next_y == 0)
            {
               map_x += dir_x;
               dist += next_x;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return null;
               }
               px += param1.dx * next_x;
               py += param1.dy * next_x;
               px -= dir_x * g.scale;
               if(isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
               {
                  return new RayCastReport(param2[map_y][map_x].b,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,param2[map_y][map_x].b.sideOf(map_x * g.scale + px,map_y * g.scale + py));
               }
            }
            else
            {
               map_y += dir_y;
               dist += next_y;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return null;
               }
               px += param1.dx * next_y;
               py += param1.dy * next_y;
               py -= dir_y * g.scale;
               if(isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
               {
                  return new RayCastReport(param2[map_y][map_x].b,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,param2[map_y][map_x].b.sideOf(map_x * g.scale + px,map_y * g.scale + py));
               }
            }
            var _loc4_:int = 1;
            i = _loc4_;
         }
         return null;
      }
      
      public static function playerCast(param1:Line, param2:Array, param3:Player) : RayCastReport
      {
         found = false;
         map_x = param1.a.x * g.SCALE >> 0;
         map_y = param1.a.y * g.SCALE >> 0;
         if(g.blocks_in_play[map_y][map_x] == g.IN_PLAY)
         {
            return new RayCastReport(null,map_x,map_y,param1.a.x,param1.a.y,param2[map_y][map_x].b.sideOf(param1.a.x,param1.a.y));
         }
         if(param1.dx != 0)
         {
            DX = 1 / param1.dx;
         }
         else
         {
            DX = 0;
         }
         if(param1.dy != 0)
         {
            DY = 1 / param1.dy;
         }
         else
         {
            DY = 0;
         }
         dir_x = param1.dx < 0 ? -1 : 1;
         dir_y = param1.dy < 0 ? -1 : 1;
         px = param1.a.x - map_x * g.scale;
         py = param1.a.y - map_y * g.scale;
         tx = param1.dx < 0 ? 0 : g.scale;
         ty = param1.dy < 0 ? 0 : g.scale;
         dist = 0;
         i = 0;
         while(i < 100)
         {
            next_x = Math.abs((px - tx) * DX);
            next_y = Math.abs((py - ty) * DY);
            if(next_x < next_y || next_y == 0)
            {
               map_x += dir_x;
               dist += next_x;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return new RayCastReport(null,map_x,map_y,param1.b.x,param1.b.y,0,found);
               }
               px += param1.dx * next_x;
               py += param1.dy * next_x;
               px -= dir_x * g.scale;
               if(!found && map_x >= param3.map_x - 1 && map_x <= param3.map_x + 1 && map_y >= param3.map_y - 1 && map_y <= param3.map_y + 1)
               {
                  line_rect.x = Math.min(param1.a.x,map_x * g.scale + px);
                  line_rect.y = Math.min(param1.a.y,map_y * g.scale + py);
                  line_rect.width = Math.abs(param1.a.x - (map_x * g.scale + px));
                  line_rect.height = Math.abs(param1.a.y - (map_y * g.scale + py));
                  if(line_rect.intersects(param3.collision_rect))
                  {
                     if(param1.a.x >= param3.collision_rect.x && param1.a.x < param3.collision_rect.x + param3.collision_rect.width && param1.b.x >= param3.collision_rect.x && param1.b.x < param3.collision_rect.x + param3.collision_rect.width)
                     {
                        found = true;
                     }
                     else if(param1.a.y >= param3.collision_rect.y && param1.a.y < param3.collision_rect.y + param3.collision_rect.height && param1.b.y >= param3.collision_rect.y && param1.b.y < param3.collision_rect.y + param3.collision_rect.height)
                     {
                        found = true;
                     }
                     else
                     {
                        corn = param3.collision_rect.getCorners(corn);
                        num_corners_inside = 0;
                        j = 0;
                        while(j < corn.length)
                        {
                           vx = corn[j].x - param1.a.x;
                           vy = corn[j].y - param1.a.y;
                           dot = vx * param1.rx + vy * param1.ry;
                           if(dot < 0)
                           {
                              var _loc5_:int = 1;
                              num_corners_inside = _loc5_;
                           }
                           _loc5_ = 1;
                           j = _loc5_;
                        }
                        if(!(num_corners_inside == 0 || num_corners_inside == 4))
                        {
                           found = true;
                        }
                     }
                  }
               }
               if(g.blocks_in_play[map_y][map_x] == g.IN_PLAY)
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,null,found);
               }
            }
            else
            {
               map_y += dir_y;
               dist += next_y;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return new RayCastReport(null,map_x,map_y,param1.b.x,param1.b.y,0,found);
               }
               px += param1.dx * next_y;
               py += param1.dy * next_y;
               py -= dir_y * g.scale;
               if(!found && map_x >= param3.map_x - 1 && map_x <= param3.map_x + 1 && map_y >= param3.map_y - 1 && map_y <= param3.map_y + 1)
               {
                  line_rect.x = Math.min(param1.a.x,map_x * g.scale + px);
                  line_rect.y = Math.min(param1.a.y,map_y * g.scale + py);
                  line_rect.width = Math.abs(param1.a.x - (map_x * g.scale + px));
                  line_rect.height = Math.abs(param1.a.y - (map_y * g.scale + py));
                  if(line_rect.intersects(param3.collision_rect))
                  {
                     if(param1.a.x >= param3.collision_rect.x && param1.a.x < param3.collision_rect.x + param3.collision_rect.width && param1.b.x >= param3.collision_rect.x && param1.b.x < param3.collision_rect.x + param3.collision_rect.width)
                     {
                        found = true;
                     }
                     else if(param1.a.y >= param3.collision_rect.y && param1.a.y < param3.collision_rect.y + param3.collision_rect.height && param1.b.y >= param3.collision_rect.y && param1.b.y < param3.collision_rect.y + param3.collision_rect.height)
                     {
                        found = true;
                     }
                     else
                     {
                        corn = param3.collision_rect.getCorners(corn);
                        num_corners_inside = 0;
                        j = 0;
                        while(j < corn.length)
                        {
                           vx = corn[j].x - param1.a.x;
                           vy = corn[j].y - param1.a.y;
                           dot = vx * param1.rx + vy * param1.ry;
                           if(dot < 0)
                           {
                              _loc5_ = 1;
                              num_corners_inside = _loc5_;
                           }
                           _loc5_ = 1;
                           j = _loc5_;
                        }
                        if(!(num_corners_inside == 0 || num_corners_inside == 4))
                        {
                           found = true;
                        }
                     }
                  }
               }
               if(g.blocks_in_play[map_y][map_x] == g.IN_PLAY)
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,null,found);
               }
            }
            _loc5_ = 1;
            i = _loc5_;
         }
         return null;
      }
      
      public static function ropeCast(param1:Line, param2:Array) : RayCastReport
      {
         found = false;
         map_x = param1.a.x * g.SCALE >> 0;
         map_y = param1.a.y * g.SCALE >> 0;
         if(isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
         {
            g.debug.drawRect(map_x * g.scale,map_y * g.scale,g.scale,g.scale);
            found = true;
            report = new RayCastReport(param2[map_y][map_x].b,map_x,map_y,param1.a.x,param1.a.y,param2[map_y][map_x].b.sideOf(param1.a.x,param1.a.y));
         }
         if(param1.dx != 0)
         {
            DX = 1 / param1.dx;
         }
         else
         {
            DX = 0;
         }
         if(param1.dy != 0)
         {
            DY = 1 / param1.dy;
         }
         else
         {
            DY = 0;
         }
         dir_x = param1.dx < 0 ? -1 : 1;
         dir_y = param1.dy < 0 ? -1 : 1;
         px = param1.a.x - map_x * g.scale;
         py = param1.a.y - map_y * g.scale;
         tx = param1.dx < 0 ? 0 : g.scale;
         ty = param1.dy < 0 ? 0 : g.scale;
         dist = 0;
         i = 0;
         while(i < 100)
         {
            next_x = Math.abs((px - tx) * DX);
            next_y = Math.abs((py - ty) * DY);
            if(next_x < next_y)
            {
               map_x += dir_x;
               dist += next_x;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return null;
               }
               px += param1.dx * next_x;
               py += param1.dy * next_x;
               px -= dir_x * g.scale;
               if(!found && isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
               {
                  report = new RayCastReport(param2[map_y][map_x].b,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,param2[map_y][map_x].b.sideOf(map_x * g.scale + px,map_y * g.scale + py));
                  found = true;
               }
               else if(found)
               {
                  report.ex = map_x * g.scale + px;
                  report.ey = map_y * g.scale + py;
                  report.exit_side = report.block.sideOf(report.ex,report.ey);
                  return report;
               }
            }
            else
            {
               map_y += dir_y;
               dist += next_y;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return null;
               }
               px += param1.dx * next_y;
               py += param1.dy * next_y;
               py -= dir_y * g.scale;
               if(!found && isNaN(param2[map_y][map_x]) && param2[map_y][map_x] != null && Boolean(param2[map_y][map_x].block))
               {
                  report = new RayCastReport(param2[map_y][map_x].b,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py,param2[map_y][map_x].b.sideOf(map_x * g.scale + px,map_y * g.scale + py));
                  found = true;
               }
               else if(found)
               {
                  report.ex = map_x * g.scale + px;
                  report.ey = map_y * g.scale + py;
                  report.exit_side = report.block.sideOf(report.ex,report.ey);
                  return report;
               }
            }
            var _loc4_:int = 1;
            i = _loc4_;
         }
         return null;
      }
      
      public static function initCast(param1:Line, param2:Array) : RayCastReport
      {
         map_x = param1.a.x * g.SCALE >> 0;
         map_y = param1.a.y * g.SCALE >> 0;
         if(TileMaker.isBlock(param2[map_y][map_x]))
         {
            return new RayCastReport(null,map_x,map_y,param1.a.x,param1.a.y);
         }
         if(param1.dx != 0)
         {
            DX = 1 / param1.dx;
         }
         else
         {
            DX = 0;
         }
         if(param1.dy != 0)
         {
            DY = 1 / param1.dy;
         }
         else
         {
            DY = 0;
         }
         dir_x = param1.dx < 0 ? -1 : 1;
         dir_y = param1.dy < 0 ? -1 : 1;
         px = param1.a.x - map_x * g.scale;
         py = param1.a.y - map_y * g.scale;
         tx = param1.dx < 0 ? 0 : g.scale;
         ty = param1.dy < 0 ? 0 : g.scale;
         dist = 0;
         i = 0;
         while(i < 1000)
         {
            next_x = Math.abs((px - tx) * DX);
            next_y = Math.abs((py - ty) * DY);
            if(next_x < next_y || next_y == 0)
            {
               map_x += dir_x;
               dist += next_x;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py);
               }
               px += param1.dx * next_x;
               py += param1.dy * next_x;
               px -= dir_x * g.scale;
               if(TileMaker.isBlock(param2[map_y][map_x]))
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py);
               }
            }
            else
            {
               map_y += dir_y;
               dist += next_y;
               if(dist > param1.len || map_x < 0 || map_y < 0 || map_x >= param2[0].length || map_y >= param2.length)
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py);
               }
               px += param1.dx * next_y;
               py += param1.dy * next_y;
               py -= dir_y * g.scale;
               if(TileMaker.isBlock(param2[map_y][map_x]))
               {
                  return new RayCastReport(null,map_x,map_y,map_x * g.scale + px,map_y * g.scale + py);
               }
            }
            var _loc4_:int = 1;
            i = _loc4_;
         }
         return null;
      }
   }
}


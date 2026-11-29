package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Spider extends Encounter
   {
      
      public static const SPEED:Number = 8;
      
      public static const TURN_SPEED:Number = 6;
      
      public static const MOVING:int = 1;
      
      public static const TURNING:int = 2;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const UP_ID:int = 369;
      
      public static const RIGHT_ID:int = 360;
      
      public static const DOWN_ID:int = 335;
      
      public static const LEFT_ID:int = 370;
      
      public var dir:int;
      
      public var collision_rect:Rect;
      
      public var angle:Number;
      
      public var best_h:int;
      
      public var state:int;
      
      public var r:Number;
      
      public var nodes:Array;
      
      public var best_node:Node;
      
      public var ball:Sprite;
      
      public function Spider(param1:int, param2:MovieClip, param3:Game)
      {
         super(param2,param3,true);
         has_main = true;
         has_collision = true;
         this.dir = param1;
         map_x = x * param3.SCALE >> 0;
         map_y = y * param3.SCALE >> 0;
         this.nodes = new Array();
         this.nodes[0] = new Node();
         this.nodes[1] = new Node();
         this.nodes[2] = new Node();
         this.nodes[3] = new Node();
         if(param3.alert_state == param3.INACTIVE || param3.player == null)
         {
            this.selectPatrolPath();
         }
         else
         {
            this.selectSeekPath();
         }
         this.state = MOVING;
         if(this.dir == DOWN)
         {
            param2.rotation = this.angle = 90;
         }
         else if(this.dir == RIGHT)
         {
            param2.rotation = this.angle = 0;
         }
         else if(this.dir == UP)
         {
            param2.rotation = this.angle = -90;
         }
         else if(this.dir == LEFT)
         {
            param2.rotation = this.angle = 180;
         }
         this.collision_rect = new Rect(x - 16,y - 16,32,32);
         this.ball = new SpiderBallMC();
         this.ball.rotation = -param2.rotation;
         param2.addChildAt(this.ball,0);
         reward = new HiddenInt(10);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         param1.hit();
         this.kill();
      }
      
      public function move() : void
      {
         if(this.dir == UP)
         {
            y -= SPEED;
         }
         else if(this.dir == RIGHT)
         {
            x += SPEED;
         }
         else if(this.dir == LEFT)
         {
            x -= SPEED;
         }
         else if(this.dir == DOWN)
         {
            y += SPEED;
         }
         map_x = x * g.SCALE >> 0;
         map_y = y * g.SCALE >> 0;
      }
      
      public function selectSeekPath() : void
      {
         this.best_h = int.MAX_VALUE;
         this.nodes[3].x = map_x;
         this.nodes[3].y = map_y - 1;
         this.nodes[3].walkable = map_y > 0 && (g.block_map[this.nodes[3].y][this.nodes[3].x] == 0 || g.block_map[this.nodes[3].y][this.nodes[3].x] == null);
         this.nodes[3].setH(g.player.map_x,g.player.map_y);
         this.nodes[0].x = map_x + 1;
         this.nodes[0].y = map_y;
         this.nodes[0].walkable = map_x < g.scroller.width - 1 && (g.block_map[this.nodes[0].y][this.nodes[0].x] == 0 || g.block_map[this.nodes[0].y][this.nodes[0].x] == null);
         this.nodes[0].setH(g.player.map_x,g.player.map_y);
         this.nodes[1].x = map_x;
         this.nodes[1].y = map_y + 1;
         this.nodes[1].walkable = map_y < g.scroller.height - 1 && (g.block_map[this.nodes[1].y][this.nodes[1].x] == 0 || g.block_map[this.nodes[1].y][this.nodes[1].x] == null);
         this.nodes[1].setH(g.player.map_x,g.player.map_y);
         this.nodes[2].x = map_x - 1;
         this.nodes[2].y = map_y;
         this.nodes[2].walkable = map_x > 0 && (g.block_map[this.nodes[2].y][this.nodes[2].x] == 0 || g.block_map[this.nodes[2].y][this.nodes[2].x] == null);
         this.nodes[2].setH(g.player.map_x,g.player.map_y);
         var _loc1_:int = 0;
         while(_loc1_ < this.nodes.length)
         {
            if(Boolean(this.nodes[_loc1_].walkable) && this.nodes[_loc1_].h < this.best_h)
            {
               this.best_h = this.nodes[_loc1_].h;
               this.best_node = this.nodes[_loc1_];
            }
            _loc1_++;
         }
         if(this.best_node.y < map_y)
         {
            if(this.dir != UP)
            {
               this.dir = UP;
               tile_id = UP_ID;
               this.angle = -90;
               this.state = TURNING;
            }
         }
         else if(this.best_node.x > map_x)
         {
            if(this.dir != RIGHT)
            {
               this.dir = RIGHT;
               tile_id = RIGHT_ID;
               this.angle = 0;
               this.state = TURNING;
            }
         }
         else if(this.best_node.y > map_y)
         {
            if(this.dir != DOWN)
            {
               this.dir = DOWN;
               tile_id = DOWN_ID;
               this.angle = 90;
               this.state = TURNING;
            }
         }
         else if(this.best_node.x < map_x)
         {
            if(this.dir != LEFT)
            {
               this.dir = LEFT;
               tile_id = LEFT_ID;
               this.angle = 180;
               this.state = TURNING;
            }
         }
      }
      
      public function kill() : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         NitromeGame.bonus.buddha.value = 0;
         var _loc1_:MovieClip = new BangSmallMC();
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.explosion_holder.addChild(_loc1_);
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         if(!spawned)
         {
            g.addScore(reward.value);
         }
         else
         {
            g.addScore(reward.value / 10);
         }
         this.kill();
      }
      
      public function selectPatrolPath() : void
      {
         if(this.dir == UP || this.dir == DOWN)
         {
            if(this.dir == UP)
            {
               if(map_y == 0 || !(g.block_map[map_y - 1][map_x] == 0 || g.block_map[map_y - 1][map_x] == null))
               {
                  this.dir = DOWN;
                  tile_id = DOWN_ID;
                  this.angle = 90;
                  this.state = TURNING;
                  mc.rotation += 1;
               }
            }
            else if(this.dir == DOWN)
            {
               if(map_y == g.scroller.height - 1 || !(g.block_map[map_y + 1][map_x] == 0 || g.block_map[map_y + 1][map_x] == null))
               {
                  this.dir = UP;
                  tile_id = UP_ID;
                  this.angle = -90;
                  this.state = TURNING;
               }
            }
         }
         else if(this.dir == RIGHT || this.dir == LEFT)
         {
            if(this.dir == LEFT)
            {
               if(map_x == 0 || !(g.block_map[map_y][map_x - 1] == 0 || g.block_map[map_y][map_x - 1] == null))
               {
                  this.dir = RIGHT;
                  tile_id = RIGHT_ID;
                  this.angle = 0;
                  this.state = TURNING;
                  mc.rotation += 1;
               }
            }
            else if(this.dir == RIGHT)
            {
               if(map_x == g.scroller.width - 1 || !(g.block_map[map_y][map_x + 1] == 0 || g.block_map[map_y][map_x + 1] == null))
               {
                  this.dir = LEFT;
                  tile_id = LEFT_ID;
                  this.angle = 180;
                  this.state = TURNING;
               }
            }
         }
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.collision_rect.intersects(param1);
      }
      
      public function main() : void
      {
         if(!g.scroller.contains(x,y))
         {
            remove();
            return;
         }
         if(this.state == MOVING)
         {
            this.move();
            if(this.dir == UP || this.dir == DOWN)
            {
               if((y - 32) * g.SCALE == map_y)
               {
                  if(g.alert_state == g.ACTIVE)
                  {
                     this.selectSeekPath();
                  }
                  else if(g.alert_state == g.INACTIVE)
                  {
                     this.selectPatrolPath();
                  }
               }
            }
            else if(this.dir == LEFT || this.dir == RIGHT)
            {
               if((x - 32) * g.SCALE == map_x)
               {
                  if(g.alert_state == g.ACTIVE)
                  {
                     this.selectSeekPath();
                  }
                  else if(g.alert_state == g.INACTIVE)
                  {
                     this.selectPatrolPath();
                  }
               }
            }
         }
         else if(this.state == TURNING)
         {
            if(Math.abs(this.angle - mc.rotation) <= TURN_SPEED)
            {
               mc.rotation = this.angle;
               this.state = MOVING;
            }
            else
            {
               this.r = mc.rotation;
               this.r += Math.abs(this.angle - this.r) > 180 ? (this.r < this.angle ? 360 : -360) : 0;
               this.r += this.angle - this.r > 0 ? TURN_SPEED : -TURN_SPEED;
               mc.rotation = this.r;
               this.ball.rotation = -mc.rotation;
            }
         }
         this.updateMC();
         this.updateCollisionRect();
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - 16;
         this.collision_rect.y = y - 16;
      }
   }
}


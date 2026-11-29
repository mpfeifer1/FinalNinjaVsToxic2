package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Rect;
   import flash.display.BlendMode;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Sniper extends Encounter
   {
      
      public var collision_rect:Rect;
      
      public var sight:SniperSight;
      
      public function Sniper(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         this.collision_rect = new Rect(param1.x + 5,param1.y + 10,46,46);
         map_x = init_x = param1.x * param2.SCALE >> 0;
         map_y = init_x = param1.y * param2.SCALE >> 0;
         var _loc3_:Boolean = false;
         var _loc4_:int = 0;
         while(_loc4_ < param2.encounters.length)
         {
            if(param2.encounters[_loc4_].map_x == init_x && param2.encounters[_loc4_].map_y == init_y && param2.encounters[_loc4_] != this)
            {
               if(param2.encounters[_loc4_] is SniperSight)
               {
                  this.sight = param2.encounters[_loc4_];
                  _loc3_ = true;
                  break;
               }
            }
            _loc4_++;
         }
         if(!_loc3_)
         {
            this.createSight();
         }
         reward = new HiddenInt(70);
      }
      
      public function createSight() : void
      {
         var _loc1_:MovieClip = null;
         _loc1_ = new SightMC();
         _loc1_.blendMode = BlendMode.SCREEN;
         _loc1_.gotoAndStop(1);
         _loc1_.x = this.collision_rect.x + this.collision_rect.width * 0.5;
         _loc1_.y = this.collision_rect.y + this.collision_rect.height * 0.5;
         g.light_holder.addChild(_loc1_);
         this.sight = new SniperSight(_loc1_,g);
         this.sight.map_x = init_x;
         this.sight.map_y = init_y;
      }
      
      override public function remove() : void
      {
         if(active)
         {
            active = false;
            g.scroller.map_array_layers[layer][init_y][init_x] = tile_id;
         }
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
         NitromeGame.sound_manager.playSound("smithdie");
         this.kill(param1.x - param1.px);
      }
      
      public function kill(param1:Number) : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         NitromeGame.bonus.buddha.value = 0;
         var _loc2_:MovieClip = new BangSmallMC();
         _loc2_.x = this.collision_rect.x + this.collision_rect.width * 0.5;
         _loc2_.y = this.collision_rect.y + this.collision_rect.height * 0.5;
         this.sight.kill();
         g.explosion_holder.addChild(_loc2_);
         g.scroller.map_array_layers[layer][map_y][map_x] = 0;
         g.addDebris(_loc2_.x,_loc2_.y,param1 > 0 ? 10 : -10,"BorgDebris1","BorgDebris2","BorgDebris3");
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
   }
}


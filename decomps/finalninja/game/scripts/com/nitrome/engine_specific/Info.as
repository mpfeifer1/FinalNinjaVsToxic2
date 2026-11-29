package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class Info extends Encounter
   {
      
      public var collision_rect:Rect;
      
      public var text:String;
      
      public var colliding:Boolean;
      
      public var text_up:Boolean;
      
      public function Info(param1:String, param2:Sprite, param3:Game)
      {
         super(param2,param3,false);
         this.text = param1;
         this.text_up = false;
         this.colliding = false;
         has_main = true;
         this.collision_rect = new Rect(x + 12,y + 11,39,44);
      }
      
      public function main() : void
      {
         if(this.text_up)
         {
            if(!this.colliding)
            {
               this.text_up = false;
               g.hideTextMessage();
            }
            this.colliding = false;
         }
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(!active)
         {
            return;
         }
         if(!this.text_up)
         {
            this.text_up = true;
            g.textMessage(this.text);
         }
         this.colliding = true;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.collision_rect.intersects(param1);
      }
   }
}

